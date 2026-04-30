use std::{
  pin::Pin,
  sync::Arc,
  time::{Duration, SystemTime},
};

use log::debug;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};
use yang_model::{
  YangElement,
  gnmi::{
    g_nmi_server::GNmi, subscribe_request::Request as InnerSubscribeRequest,
    subscribe_response::Response::Update as SubscribeUpdate, subscription_list::Mode, *,
  },
};

use crate::gpus_overview::GpuSource;

const DEFAULT_SAMPLE_INTERVAL_NANOS: u64 = 10_000_000_000;

type TonicResult<T> = Result<Response<T>, TonicStatus>;

fn get_timestamp() -> i64 {
  SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos().try_into().unwrap()
}

#[derive(Clone)]
pub struct GNmiImpl {
  pub supported_models: Vec<ModelData>,
  pub gpu_source: Arc<GpuSource>,
}

impl GNmiImpl {
  fn get_notification(
    gpu_source: &GpuSource,
    maybe_prefix: Option<&Path>,
    maybe_path: Option<&Path>,
  ) -> Result<Notification, TonicStatus> {
    let gpus_overview = gpu_source.get_gpus_overview()?;

    let after_prefix = match maybe_prefix {
      None => Ok(vec![(Vec::new(), gpus_overview.as_dyn())]),
      Some(p) => gpus_overview.accept_path(Vec::new(), &p.elem),
    }?;

    let elements = match maybe_path {
      None => after_prefix,
      Some(p) => after_prefix
        .iter()
        .map(|(walked_path, el)| el.accept_path(walked_path.clone(), &p.elem))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect(),
    };

    let update = elements
      .iter()
      .map(|(walked_path, el)| Update {
        val: el.get_value(),
        path: Some(Path { elem: walked_path.clone(), ..Path::default() }),
        ..Update::default()
      })
      .collect();

    Ok(Notification {
      timestamp: get_timestamp(),
      prefix: maybe_prefix.cloned(),
      update,
      ..Notification::default()
    })
  }

  fn get_subscribe_response(
    gpu_source: &GpuSource,
    maybe_prefix: Option<&Path>,
    maybe_path: Option<&Path>,
  ) -> Result<SubscribeResponse, TonicStatus> {
    Ok(SubscribeResponse {
      response: Some(SubscribeUpdate(Self::get_notification(gpu_source, maybe_prefix, maybe_path)?)),
      ..SubscribeResponse::default()
    })
  }
}

#[tonic::async_trait]
impl GNmi for GNmiImpl {
  async fn capabilities(
    &self,
    _request: Request<CapabilityRequest>,
  ) -> TonicResult<CapabilityResponse> {
    Ok(Response::new(CapabilityResponse {
      g_nmi_version: "0.10.0".to_string(),
      supported_encodings: vec![Encoding::Json.into()],
      supported_models: self.supported_models.clone(),
      extension: vec![],
    }))
  }

  async fn get(&self, request: Request<GetRequest>) -> TonicResult<GetResponse> {
    let get_request = request.into_inner();

    match get_request.encoding() {
      Encoding::Json | Encoding::JsonIetf => Ok(()),
      _ => Err(TonicStatus::unimplemented("Only JSON or JSON_IETF supported!")),
    }?;

    let GetRequest { prefix: maybe_prefix, path: paths, .. } = &get_request;

    let notification = paths
      .iter()
      .map(|path| Self::get_notification(&self.gpu_source, maybe_prefix.as_ref(), Some(path)))
      .collect::<Result<Vec<_>, _>>()?;

    Ok(Response::new(GetResponse { notification, ..GetResponse::default() }))
  }

  async fn set(&self, request: Request<SetRequest>) -> TonicResult<SetResponse> {
    debug!("Ignoring set request: {request:?}");

    Err(TonicStatus::unimplemented("No set operation is supported!"))
  }

  type SubscribeStream = Pin<Box<dyn Stream<Item = Result<SubscribeResponse, TonicStatus>> + Send>>;

  async fn subscribe(
    &self,
    request: Request<Streaming<SubscribeRequest>>,
  ) -> TonicResult<Self::SubscribeStream> {
    let mut request_stream = request.into_inner();

    // TODO: ignores all but the first request!
    let Some(SubscribeRequest { request: Some(request), .. }) = request_stream.message().await?
    else {
      return Err(TonicStatus::aborted("No subscribe available..."));
    };

    debug!("Got subscribe_request::Request {request:?}");

    let subscription_list = match request {
      InnerSubscribeRequest::Subscribe(subscribe) => Ok(subscribe),
      InnerSubscribeRequest::Poll(poll) => {
        debug!("Ignoring SUBSCRIBE with poll {poll:?}");
        Err(TonicStatus::unimplemented("Poll isn't supported yet!"))
      }
    }?;

    match subscription_list.mode() {
      Mode::Once => {
        let gpu_source = Arc::clone(&self.gpu_source);
        let responses = subscription_list.subscription.into_iter().map(move |subscription| {
          Self::get_subscribe_response(
            &gpu_source,
            subscription_list.prefix.as_ref(),
            subscription.path.as_ref(),
          )
        });

        Ok(Response::new(Box::pin(tokio_stream::iter(responses)) as Self::SubscribeStream))
      }

      Mode::Stream => {
        let SubscriptionList { prefix: maybe_prefix, subscription: subscriptions, .. } =
          subscription_list;

        let (tx, rx) = tokio::sync::mpsc::channel::<Result<SubscribeResponse, TonicStatus>>(16);

        for Subscription { path: maybe_path, sample_interval, .. } in subscriptions {
          let maybe_prefix = maybe_prefix.clone();
          let tx = tx.clone();
          let gpu_source = Arc::clone(&self.gpu_source);

          let interval_duration =
            if sample_interval == 0 { DEFAULT_SAMPLE_INTERVAL_NANOS } else { sample_interval };

          tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_nanos(interval_duration));

            loop {
              interval.tick().await;

              let response = Self::get_subscribe_response(
                &gpu_source,
                maybe_prefix.as_ref(),
                maybe_path.as_ref(),
              );

              if tx.send(response).await.is_err() {
                break;
              }
            }
          });
        }

        Ok(Response::new(Box::pin(ReceiverStream::new(rx)) as Self::SubscribeStream))
      }

      Mode::Poll => Err(TonicStatus::unimplemented("Poll is not yet supported!")),
    }
  }
}
