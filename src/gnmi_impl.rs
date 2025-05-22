use std::time::SystemTime;

use tonic::{Request, Response, Status as TonicStatus, Streaming, codegen::tokio_stream::Stream};

use crate::gnmi::{
  CapabilityRequest, CapabilityResponse, Encoding, GetRequest, GetResponse, ModelData, Notification, Path, SetRequest,
  SetResponse, SubscribeRequest, SubscribeResponse, TypedValue, Update, g_nmi_server::GNmi, typed_value::Value,
};
use crate::nvidia_smi::get_gpus_overview;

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
  /*
  fn get_updates_for_path<'a>(
    elements_after_prefix: &Vec<&YangElement>,
    path: &'a Path,
  ) -> Result<Vec<Update>, YangError<'a>> {
    let mut updates = Vec::<Update>::new();

    for element_after_prefix in elements_after_prefix {
      for element_after_path in element_after_prefix.walk_path(&path.elem)? {
        updates.push(Update {
          val: element_after_path.get_value(),
          path: Some(path.clone()),
          ..Update::default()
        })
      }
    }

    Ok(updates)
  }
  */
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

    println!("{gpus_overview:#?}");

    // TODO: walk prefix...

    /*
    let yang_model = &self.yang_element.lock().expect("Could not lock mutex!");

    // walk prefix if available
    let elems_after_prefix = match maybe_prefix {
      Some(prefix) => yang_model.walk_path(&prefix.elem)?,
      None => vec![yang_model.deref()],
    };
    */

    let timestamp = get_timestamp();
    let mut notifications = Vec::new();

    /*
    for path in paths {
      notifications.push(Notification {
        timestamp,
        prefix: maybe_prefix.clone(),
        update: GNmiImpl::get_updates_for_path(&elems_after_prefix, path)?,
        ..Notification::default()
      });
    }
    */

    Ok(Response::new(GetResponse {
      notification: notifications,
      ..GetResponse::default()
    }))
  }

  async fn set(&self, _request: Request<SetRequest>) -> TonicResult<SetResponse> {
    let SetRequest {
      prefix: ref maybe_prefix,
      update: updates,
      ..
    } = _request.into_inner();

    /*
    let yang_model = &mut self.yang_element.lock().expect("Could not lock mutex!");

    let mut elements_after_prefix = match maybe_prefix {
      Some(prefix) => yang_model.walk_path_mut(&prefix.elem)?,
      None => vec![yang_model.deref_mut()],
    };
    */

    let real_updates = updates
      .iter()
      .flat_map(|Update { path, val, .. }| match (path, val) {
        (Some(path), Some(val)) => Some((path, val)),
        _ => None,
      })
      .collect::<Vec<_>>();

    let mut update_results = Vec::new();

    /*
    for (path, val) in real_updates {
      for elem_after_prefix in &mut elements_after_prefix {
        for elem_after_path in elem_after_prefix.walk_path_mut(&path.elem)? {
          elem_after_path.set_value(val)?;
        }
      }

      update_results.push(UpdateResult {
        op: Operation::Update.into(),
        path: Some(path.clone()),
        ..UpdateResult::default()
      });
    }
    */

    Ok(Response::new(SetResponse {
      prefix: maybe_prefix.clone(),
      timestamp: get_timestamp(),
      response: update_results,
      ..SetResponse::default()
    }))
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
    todo!()
  }
}
