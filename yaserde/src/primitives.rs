use crate::{de, ser};

pub fn serialize_primitives<S, YS>(
  self_bypass: &S,
  default_name: &str,
  writer: &mut YS,
  serialize_function: impl FnOnce(&S) -> String,
) -> Result<(), String>
where
  YS: ser::YaSerializer,
{
  let name = writer
    .get_start_event_name()
    .unwrap_or_else(|| default_name.to_string());

  if !writer.skip_start_end() {
    writer.write_start(&name)?;
  }

  writer
    .write_as_text(serialize_function(self_bypass).as_str())
    .map_err(|_e| format!("Element value {name:?} write failed"))?;

  if !writer.skip_start_end() {
    writer.write_end(&name)?;
  }

  Ok(())
}

pub fn deserialize_primitives<'de, S, YD>(
  reader: &mut YD,
  deserialize_function: impl FnOnce(&str) -> Result<S, String>,
) -> Result<S, String>
where
  YD: de::YaDeserializer<'de>,
{
  if let Ok(xml::reader::XmlEvent::StartElement { .. }) = reader.peek() {
    reader.next_event()?;
  } else {
    return Err("Start element not found".to_string());
  }

  if let Ok(xml::reader::XmlEvent::Characters(ref text)) = reader.peek() {
    deserialize_function(text)
  } else {
    deserialize_function("")
  }
}
