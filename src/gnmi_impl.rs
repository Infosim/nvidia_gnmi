use std::time::SystemTime;

use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};

use crate::gnmi::{
  CapabilityRequest, CapabilityResponse, Encoding, GetRequest, GetResponse, ModelData, Notification, Path, SetRequest,
  SetResponse, SubscribeRequest, SubscribeResponse, TypedValue, Update, g_nmi_server::GNmi, typed_value::Value,
};
use crate::nvidia_smi::get_gpus_overview;
use crate::yang::{YangElement, YangResult};

type TonicResult<T> = Result<Response<T>, TonicStatus>;

fn get_timestamp() -> i64 {
  SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)
    .unwrap()
    .as_nanos()
    .try_into()
    .unwrap()
}

#[deprecated]
fn make_skr_notification(path: Option<Path>, skr_value: i64) -> Notification {
  Notification {
    timestamp: get_timestamp(),
    update: vec![Update {
      path,
      val: Some(TypedValue {
        value: Some(Value::IntVal(skr_value)),
      }),
      ..Update::default()
    }],
    ..Notification::default()
  }
}

pub struct GNmiImpl {
  pub supported_models: Vec<ModelData>,
}

impl GNmiImpl {
  fn get_updates_for_path<'a>(elements_after_prefix: &Vec<&YangElement>, path: &'a Path) -> YangResult<Vec<Update>> {
    let mut updates = Vec::<Update>::new();

    for element_after_prefix in elements_after_prefix {
      for element_after_path in element_after_prefix.accept_path(&path.elem)? {
        updates.push(Update {
          val: element_after_path.get_value(),
          path: Some(path.clone()),
          ..Update::default()
        })
      }
    }

    Ok(updates)
  }
}

#[tonic::async_trait]
impl GNmi for GNmiImpl {
  async fn capabilities(&self, _request: Request<CapabilityRequest>) -> TonicResult<CapabilityResponse> {
    Ok(Response::new(CapabilityResponse {
      g_nmi_version: "0.10.0".to_string(),
      supported_encodings: vec![Encoding::Json.into()],
      supported_models: self.supported_models.clone(),
      extension: vec![],
    }))
  }

  async fn get(&self, request: Request<GetRequest>) -> TonicResult<GetResponse> {
    let GetRequest {
      prefix: maybe_prefix,
      path: paths,
      ..
    } = &request.into_inner();

    let gpus_overview = get_gpus_overview().map_err(|err| TonicStatus::from_error(Box::new(err)))?;

    let elements_after_prefix = match maybe_prefix {
      None => Ok(vec![&gpus_overview]),
      Some(prefix) => gpus_overview.accept_path(&prefix.elem),
    }?;

    let mut notifications = Vec::new();

    for path in paths {
      let update = GNmiImpl::get_updates_for_path(&elements_after_prefix, path)?;

      notifications.push(Notification {
        timestamp: get_timestamp(),
        prefix: maybe_prefix.clone(),
        update,
        ..Notification::default()
      });
    }

    Ok(Response::new(GetResponse {
      notification: notifications,
      ..GetResponse::default()
    }))
  }

  async fn set(&self, _request: Request<SetRequest>) -> TonicResult<SetResponse> {
    Err(TonicStatus::unimplemented("No set operation is supported!"))
  }

  type SubscribeStream = std::pin::Pin<Box<dyn Stream<Item = Result<SubscribeResponse, TonicStatus>> + Send>>;

  async fn subscribe(&self, _request: Request<Streaming<SubscribeRequest>>) -> TonicResult<Self::SubscribeStream> {
    let _request_stream = _request.into_inner();

    // TODO: Only send value for skr back...

    /*
    let value_stream = Normal::new(NORMAL_MEAN, NORMAL_STANDARD_DEV)
      .unwrap()
      .sample_iter(StdRng::from_os_rng())
      .map(|skr_value| {
        let path = Path {
          elem: vec![PathElem {
            name: "skr".into(),
            key: HashMap::new(),
          }],
          ..Path::default()
        };

        Ok(SubscribeResponse {
          response: Some(subscribe_response::Response::Update(make_skr_notification(
            Some(path),
            skr_value.floor() as i64,
          ))),
          ..SubscribeResponse::default()
        })
      });

    let stream = Box::pin(tokio_stream::iter(value_stream).throttle(Duration::from_millis(500)));

    Ok(Response::new(stream as Self::SubscribeStream))
    */
    Err(TonicStatus::unimplemented("No set operation is supported!"))
  }
}
