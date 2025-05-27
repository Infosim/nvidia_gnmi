use std::{pin::Pin, time::SystemTime};

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};
use yang_model::{
  YangElement, YangResult,
  gnmi::{
    CapabilityRequest, CapabilityResponse, Encoding, GetRequest, GetResponse, ModelData, Notification, Path, PathElem,
    SetRequest, SetResponse, SubscribeRequest, SubscribeResponse, Subscription, SubscriptionList, Update,
    g_nmi_server::GNmi, subscribe_request::Request as InnerSubscribeRequest,
    subscribe_response::Response::Update as SubscribeUpdate,
  },
};

use crate::gpus_overview::get_gpus_overview;

type TonicResult<T> = Result<Response<T>, TonicStatus>;

fn get_timestamp() -> i64 {
  SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos().try_into().unwrap()
}

pub struct GNmiImpl {
  pub supported_models: Vec<ModelData>,
}

impl GNmiImpl {
  fn get_elements_after_path<'a>(
    elements_after_prefix: &'a [&dyn YangElement],
    path_elems: &[PathElem],
  ) -> YangResult<Vec<&'a dyn YangElement>> {
    let mut elements_after_path = Vec::new();

    for element_after_prefix in elements_after_prefix {
      elements_after_path.extend(element_after_prefix.accept_path(path_elems)?);
    }

    Ok(elements_after_path)
  }

  fn get_updates_for_path(
    elements_after_prefix: &[&dyn YangElement],
    path_elems: &[PathElem],
  ) -> YangResult<Vec<Update>> {
    let mut updates = Vec::new();

    for element_after_prefix in elements_after_prefix {
      for element_after_path in element_after_prefix.accept_path(path_elems)? {
        updates.push(Update { val: element_after_path.get_value(), ..Update::default() });
      }
    }

    Ok(updates)
  }

  fn get_subscribe_response(
    maybe_prefix: &Option<Path>,
    subscriptions: &Vec<Subscription>,
  ) -> Result<SubscribeResponse, TonicStatus> {
    let gpus_overview = get_gpus_overview()?;

    let elements_after_prefix = match &maybe_prefix {
      None => Ok(vec![gpus_overview.as_dyn()]),
      Some(prefix) => gpus_overview.accept_path(&prefix.elem),
    }?;

    let mut update = Vec::new();

    for Subscription { path: maybe_path, .. } in subscriptions {
      let elements_after_path = match maybe_path {
        None => &elements_after_prefix,
        Some(path) => &Self::get_elements_after_path(&elements_after_prefix, &path.elem)?,
      };

      for element_after_path in elements_after_path {
        update.push(Update { val: element_after_path.get_value(), ..Update::default() });
      }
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
  async fn capabilities(&self, _request: Request<CapabilityRequest>) -> TonicResult<CapabilityResponse> {
    let cap_response = CapabilityResponse {
      g_nmi_version: "0.10.0".to_string(),
      supported_encodings: vec![Encoding::Json.into()],
      supported_models: self.supported_models.clone(),
      extension: vec![],
    };

    Ok(Response::new(cap_response))
  }

  async fn get(&self, request: Request<GetRequest>) -> TonicResult<GetResponse> {
    let GetRequest { prefix: maybe_prefix, path: paths, r#type: _, encoding: _, use_models: _, .. } =
      &request.into_inner();

    let gpus_overview = get_gpus_overview()?;

    let elements_after_prefix = match maybe_prefix {
      None => Ok(vec![gpus_overview.as_dyn()]),
      Some(prefix) => gpus_overview.accept_path(&prefix.elem),
    }?;

    let timestamp = get_timestamp();

    let notification = paths
      .iter()
      .map(|path| Self::get_updates_for_path(&elements_after_prefix, &path.elem))
      .collect::<Result<Vec<_>, _>>()
      .into_iter()
      .flatten()
      .map(|update| Notification { timestamp, prefix: maybe_prefix.clone(), update, ..Notification::default() })
      .collect::<Vec<_>>();

    Ok(Response::new(GetResponse { notification, ..GetResponse::default() }))
  }

  async fn set(&self, _request: Request<SetRequest>) -> TonicResult<SetResponse> {
    Err(TonicStatus::unimplemented("No set operation is supported!"))
  }

  type SubscribeStream = Pin<Box<dyn Stream<Item = Result<SubscribeResponse, TonicStatus>> + Send>>;

  async fn subscribe(&self, request: Request<Streaming<SubscribeRequest>>) -> TonicResult<Self::SubscribeStream> {
    let mut request_stream = request.into_inner();

    // TODO: ignores all but the first request!
    let Some(SubscribeRequest { request: Some(request), .. }) = request_stream.message().await? else {
      return Err(TonicStatus::aborted("No subscribe available..."));
    };

    let subscription_list = match request {
      InnerSubscribeRequest::Subscribe(subribe) => Ok(subribe),
      InnerSubscribeRequest::Poll(_poll) => Err(TonicStatus::unimplemented("Poll isn't supported yet!")),
    }?;

    let _mode = subscription_list.mode();
    let _encoding = subscription_list.encoding();

    // TODO: this assumes that subscription_list.mode() == Mode::STREAM!
    let (tx, rx) = mpsc::channel::<Result<SubscribeResponse, TonicStatus>>(16);

    tokio::spawn(async move {
      let SubscriptionList {
        prefix: maybe_prefix,
        subscription: subscriptions,
        qos: _,
        allow_aggregation: _,
        use_models: _,
        mode: _,     // ONCE, STREAM, POLL?
        encoding: _, // can only be JSON!
        updates_only: _,
      } = &subscription_list;

      let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(10));

      let mut is_finished = false;

      while !is_finished {
        let subscribe_response = Self::get_subscribe_response(maybe_prefix, subscriptions)?;

        is_finished = tx.send(Ok(subscribe_response)).await.is_err();

        interval.tick().await;
      }

      Ok::<_, TonicStatus>(())
    });

    Ok(Response::new(Box::pin(ReceiverStream::new(rx)) as Self::SubscribeStream))
  }
}
