use std::marker::PhantomData;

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
  struct SVisitor<S, F> {
    deserialize_function: F,
    _s: PhantomData<S>,
  }

  impl<'de, S, F> de::Visitor<'de> for SVisitor<S, F>
  where
    F: FnOnce(&str) -> Result<S, String>,
  {
    type Value = S;

    fn visit_text(self, text: Option<&str>) -> Result<Self::Value, String> {
      if let Some(text) = text {
        (self.deserialize_function)(text)
      } else {
        (self.deserialize_function)("")
      }
    }
  }
  reader.deserialize_as_elem(SVisitor {
    deserialize_function,
    _s: PhantomData,
  })
}
