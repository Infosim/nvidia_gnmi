use std::{
  pin::Pin,
  time::{Duration, SystemTime},
};

use log::debug;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};
use yang_model::{
  WalkPathResult, YangElement, YangResult,
  gnmi::{
    g_nmi_server::GNmi, subscribe_request::Request as InnerSubscribeRequest,
    subscribe_response::Response::Update as SubscribeUpdate, subscription_list::Mode, *,
  },
};

use crate::gpus_overview::get_gpus_overview;

const DEFAULT_SAMPLE_INTERVAL_NANOS: u64 = 10_000_000_000;

type TonicResult<T> = Result<Response<T>, TonicStatus>;

fn get_timestamp() -> i64 {
  SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos().try_into().unwrap()
}

pub struct GNmiImpl {
  pub supported_models: Vec<ModelData>,
}

impl GNmiImpl {
  fn get_elements_after_path<'a>(
    elements_after_prefix: &'a [WalkPathResult<'a>],
    path_elems: &'a [PathElem],
  ) -> YangResult<'a, Vec<WalkPathResult<'a>>> {
    let mut elements_after_path = Vec::new();

    for (walked_path, element_after_prefix) in elements_after_prefix {
      elements_after_path
        .extend(element_after_prefix.accept_path(walked_path.clone(), path_elems)?);
    }

    Ok(elements_after_path)
  }

  fn get_updates_for_path<'a>(
    elements_after_prefix: &'a [WalkPathResult<'a>],
    path: &'a Path,
  ) -> YangResult<'a, Vec<Update>> {
    let mut updates = Vec::new();

    for (walked_path, element_after_prefix) in elements_after_prefix {
      for (walked_path, element_after_path) in
        element_after_prefix.accept_path(walked_path.clone(), &path.elem)?
      {
        // FIXME: "edit" path in accept_path to include identifier for list elements?
        updates.push(Update {
          val: element_after_path.get_value(),
          path: Some(Path { elem: walked_path.clone(), ..Path::default() }),
          ..Update::default()
        });
      }
    }

    Ok(updates)
  }

  fn get_subscribe_response<'a>(
    maybe_prefix: &'a Option<Path>,
    maybe_path: &'a Option<Path>,
  ) -> Result<SubscribeResponse, TonicStatus> {
    let gpus_overview = get_gpus_overview()?;

    let elements_after_prefix = match &maybe_prefix {
      None => Ok(vec![(Vec::new(), gpus_overview.as_dyn())]),
      Some(prefix) => gpus_overview.accept_path(Vec::new(), &prefix.elem),
    }?;

    let elements_after_path = match maybe_path {
      None => &elements_after_prefix,
      Some(path) => &Self::get_elements_after_path(&elements_after_prefix, &path.elem)?,
    };

    let mut update = Vec::new();

    for (walked_path, element_after_path) in elements_after_path {
      update.push(Update {
        val: element_after_path.get_value(),
        path: Some(Path { elem: walked_path.clone(), ..Path::default() }),
        ..Update::default()
      });
    }

    Ok(SubscribeResponse {
      response: Some(SubscribeUpdate(Notification {
        timestamp: get_timestamp(),
        prefix: maybe_prefix.clone(),
        update,
        ..Notification::default()
      })),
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
    let cap_response = CapabilityResponse {
      g_nmi_version: "0.10.0".to_string(),
      supported_encodings: vec![Encoding::Json.into()],
      supported_models: self.supported_models.clone(),
      extension: vec![],
    };

    Ok(Response::new(cap_response))
  }

  async fn get(&self, request: Request<GetRequest>) -> TonicResult<GetResponse> {
    let get_request = request.into_inner();

    match get_request.encoding() {
      Encoding::Json | Encoding::JsonIetf => Ok(()),
      _ => Err(TonicStatus::unimplemented("Only JSON or JSON_IETF supported!")),
    }?;

    let GetRequest { prefix: maybe_prefix, path: paths, r#type: _, use_models: _, .. } =
      &get_request;

    let gpus_overview = get_gpus_overview()?;

    let elements_after_prefix = match maybe_prefix {
      None => Ok(vec![(Vec::new(), gpus_overview.as_dyn())]),
      Some(prefix) => gpus_overview.accept_path(Vec::new(), &prefix.elem),
    }?;

    let timestamp = get_timestamp();

    let notification = paths
      .iter()
      .map(|path| Self::get_updates_for_path(&elements_after_prefix, &path))
      .collect::<Result<Vec<_>, _>>()
      .into_iter()
      .flatten()
      .map(|update| Notification {
        timestamp,
        prefix: maybe_prefix.clone(),
        update,
        ..Notification::default()
      })
      .collect::<Vec<_>>();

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
      InnerSubscribeRequest::Subscribe(subribe) => Ok(subribe),
      InnerSubscribeRequest::Poll(poll) => {
        debug!("Ignoring SUBSCRIBE with poll {poll:?}");
        Err(TonicStatus::unimplemented("Poll isn't supported yet!"))
      }
    }?;

    match subscription_list.mode() {
      Mode::Once => {
        let responses = subscription_list.subscription.into_iter().map(move |subscription| {
          Self::get_subscribe_response(&subscription_list.prefix, &subscription.path)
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

          let interval_duration =
            if sample_interval == 0 { DEFAULT_SAMPLE_INTERVAL_NANOS } else { sample_interval };

          tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_nanos(interval_duration));

            loop {
              interval.tick().await;

              let subscribe_response = Self::get_subscribe_response(&maybe_prefix, &maybe_path);

              if tx.send(subscribe_response).await.is_err() {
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
