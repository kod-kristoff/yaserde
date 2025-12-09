/// A **data structure** that can be serialized into any data format supported by YaSerDe.
pub trait YaSerialize: Sized {
  fn serialize<S>(&self, writer: &mut S) -> Result<(), String>
  where
    S: YaSerializer;

  // fn serialize_attributes(
  //   &self,
  //   attributes: Vec<xml::attribute::OwnedAttribute>,
  //   namespace: xml::namespace::Namespace,
  // ) -> Result<
  //   (
  //     Vec<xml::attribute::OwnedAttribute>,
  //     xml::namespace::Namespace,
  //   ),
  //   String,
  // >;
}

pub trait YaSerializer: Sized {
  type Ok;
  type Error; // FIXME: add bound Error

  fn get_start_event_name(&self) -> Option<String>;
  fn skip_start_end(&self) -> bool;

  fn write_as_text(&mut self, text: &str) -> Result<(), String>;
  fn write_start(&mut self, name: &str) -> Result<(), String>;
  fn write_end(&mut self, name: &str) -> Result<(), String>;
}
