use std::{
  marker::PhantomData,
  pin::Pin,
  sync::Arc,
  time::{Duration, SystemTime},
};

use log::debug;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};
use yang_model::{
  YangElement, YangResult,
  gnmi::{
    g_nmi_server::GNmi, subscribe_request::Request as InnerSubscribeRequest,
    subscribe_response::Response::Update as SubscribeUpdate, subscription_list::Mode, *,
  },
};

use crate::gnmi_service::GnmiService;

const DEFAULT_SAMPLE_INTERVAL_NANOS: u64 = 10_000_000_000;

type TonicResult<T> = Result<Response<T>, TonicStatus>;

fn get_timestamp() -> i64 {
  SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos().try_into().unwrap()
}

pub struct GnmiServiceWrapper<T, E, S> {
  _t: PhantomData<T>,
  _e: PhantomData<E>,
  _s: Arc<S>,
}

impl<T, E, S> GnmiServiceWrapper<T, E, S>
where
  T: YangElement,
  S: GnmiService<T, E>,
  tonic::Status: From<E>,
{
  pub fn new(s: S) -> Self { Self { _t: PhantomData, _e: PhantomData, _s: Arc::new(s) } }

  fn get_elements_after_path<'a>(
    elements_after_prefix: &'a [&dyn YangElement],
    path_elems: &'a [PathElem],
  ) -> YangResult<'a, Vec<&'a dyn YangElement>> {
    let mut elements_after_path = Vec::new();

    for element_after_prefix in elements_after_prefix {
      elements_after_path.extend(element_after_prefix.accept_path(path_elems)?);
    }

    Ok(elements_after_path)
  }

  fn get_updates_for_path<'a>(
    elements_after_prefix: &'a [&dyn YangElement],
    path: &'a Path,
  ) -> YangResult<'a, Vec<Update>> {
    let mut updates = Vec::new();

    for element_after_prefix in elements_after_prefix {
      for element_after_path in element_after_prefix.accept_path(&path.elem)? {
        let val = element_after_path.get_value();
        let path = Some(path.clone());

        updates.push(Update { val, path, ..Update::default() });
      }
    }

    debug!("New updates: {updates:?}");

    Ok(updates)
  }

  fn get_subscribe_response<'a>(
    data: &T,
    maybe_prefix: &'a Option<Path>,
    maybe_path: &'a Option<Path>,
  ) -> Result<SubscribeResponse, TonicStatus> {
    // let gpus_overview = get_gpus_overview()?;

    let elements_after_prefix = match &maybe_prefix {
      None => Ok(vec![data.as_dyn()]),
      Some(prefix) => data.accept_path(&prefix.elem),
    }?;

    let elements_after_path = match maybe_path {
      None => &elements_after_prefix,
      Some(path) => &Self::get_elements_after_path(&elements_after_prefix, &path.elem)?,
    };

    let mut update = Vec::new();

    for element_after_path in elements_after_path {
      update.push(Update {
        val: element_after_path.get_value(),
        path: maybe_path.clone(),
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
impl<T, E, S> GNmi for GnmiServiceWrapper<T, E, S>
where
  T: YangElement + Send + Sync + 'static,
  E: Send + Sync + 'static,
  S: GnmiService<T, E> + Send + Sync + 'static,
  tonic::Status: From<E>,
{
  async fn capabilities(
    &self,
    _request: Request<CapabilityRequest>,
  ) -> TonicResult<CapabilityResponse> {
    let cap_response = CapabilityResponse {
      g_nmi_version: "0.10.0".to_string(),
      supported_encodings: vec![Encoding::Json.into()],
      supported_models: S::supported_models().clone(),
      extension: vec![],
    };

    Ok(Response::new(cap_response))
  }

  async fn get(&self, request: Request<GetRequest>) -> TonicResult<GetResponse> {
    debug!("Got GET request: {:?}", request.get_ref());

    let _requested_data_type = request.get_ref().r#type();
    let _requested_encoding = request.get_ref().encoding();

    let GetRequest {
      prefix: maybe_prefix,
      path: paths,
      r#type: _,
      encoding: _,
      use_models: _,
      extension: _,
    } = request.get_ref();

    let data = self._s.self_get_data()?;

    let elements_after_prefix = match maybe_prefix {
      None => Ok(vec![data.as_dyn()]),
      Some(prefix) => data.accept_path(&prefix.elem),
    }?;

    let timestamp = get_timestamp();

    let notification = paths
      .iter()
      .map(|path| Self::get_updates_for_path(&elements_after_prefix, path))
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
    debug!("Ignoring set request: {:?}", request.get_ref());

    Err(TonicStatus::unimplemented("No set operation is supported!"))
  }

  type SubscribeStream = Pin<Box<dyn Stream<Item = Result<SubscribeResponse, TonicStatus>> + Send>>;

  async fn subscribe(
    &self,
    mut request: Request<Streaming<SubscribeRequest>>,
  ) -> TonicResult<Self::SubscribeStream> {
    let request_stream = request.get_mut();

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
        let data = self._s.self_get_data()?;
        let responses = subscription_list.subscription.into_iter().map(move |subscription| {
          Self::get_subscribe_response(&data, &subscription_list.prefix, &subscription.path)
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

          let inner = Arc::clone(&self._s);

          tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_nanos(interval_duration));

            loop {
              interval.tick().await;

              let data = inner.self_get_data()?;

              let subscribe_response =
                Self::get_subscribe_response(&data, &maybe_prefix, &maybe_path);

              if tx.send(subscribe_response).await.is_err() {
                break;
              }
            }

            Ok::<(), tonic::Status>(())
          });
        }

        Ok(Response::new(Box::pin(ReceiverStream::new(rx)) as Self::SubscribeStream))
      }

      Mode::Poll => Err(TonicStatus::unimplemented("Poll is not yet supported!")),
    }
  }
}
