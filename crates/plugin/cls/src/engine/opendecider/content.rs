use crate::SystemOneContent;
use serde::Serialize;
use serde_json::Serializer;
use serde_json::ser::Formatter;
use std::error::Error;
use std::io::{Result as IoResult, Write};

struct SpacedFormatter;

impl Formatter for SpacedFormatter {
    fn begin_array_value<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        first: bool,
    ) -> IoResult<()> {
        if first { Ok(()) } else { writer.write_all(b", ") }
    }

    fn begin_object_key<W: ?Sized + Write>(&mut self, writer: &mut W, first: bool) -> IoResult<()> {
        if first { Ok(()) } else { writer.write_all(b", ") }
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, writer: &mut W) -> IoResult<()> {
        writer.write_all(b": ")
    }
}

pub fn text(content: &SystemOneContent) -> Result<String, Box<dyn Error + Send + Sync>> {
    match content {
        SystemOneContent::Text(text) => Ok(text.clone()),
        other => {
            let mut buffer = Vec::new();
            other.serialize(&mut Serializer::with_formatter(&mut buffer, SpacedFormatter))?;
            Ok(String::from_utf8(buffer)?)
        }
    }
}
