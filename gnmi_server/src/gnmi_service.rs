use yang_model::gnmi::ModelData;

pub trait GnmiService<T, E> {
  fn supported_models() -> Vec<ModelData>;

  fn self_get_data(&self) -> Result<T, E>;
}
