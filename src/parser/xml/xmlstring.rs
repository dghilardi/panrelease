use crate::parser::FormatCodec;
use crate::parser::xml::parsexml::{XMLDocument, XMLNode};
use crate::parser::xml::value::Value;
use crate::utils::get_range;

pub struct XmlString {
    inner: String,
}

impl XmlString {
    pub fn new(input: &str) -> Self {
        Self {
            inner: String::from(input),
        }
    }
}

impl FormatCodec for XmlString {
    fn extract(&self, path: &str) -> anyhow::Result<Option<&str>> {
        let document = XMLDocument::try_from(&self.inner[..])?;

        let path_parts = path.split('/');

        let mut next = &document.content;
        for key in path_parts {
            let Some(XMLNode::Element(_, _, content)) = next.iter().find(|node| has_name(node, key)) else {
                anyhow::bail!("Parsed value is not an object");
            };
            next = content;
        }
        let Some(XMLNode::Text(Value::String(value))) = next.first() else {
            println!("{:?}", next.first());
            anyhow::bail!("Could not find {path}")
        };
        Ok(Some(*value))
    }

    fn replace(&mut self, path: &str, value: &str) -> anyhow::Result<()> {
        let Some(current) = self.extract(path)? else {
            anyhow::bail!("Could not find {path} in given xml")
        };
        let (start, end) = get_range(&self.inner, current);
        self.inner.replace_range(start..end, value);
        Ok(())
    }
}

fn has_name(node: &XMLNode, name: &str) -> bool {
    match node {
        XMLNode::Element(qualname, _, _) => qualname.get_localname().eq(name),
        _ => false
    }
}

impl ToString for XmlString {
    fn to_string(&self) -> String {
        self.inner.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_the_maven_revision_property_without_reformatting_the_pom() {
        let pom = r#"<?xml version="1.0"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <version>${revision}</version>
  <properties>
    <!-- Preserve the release configuration. -->
    <revision>1.2.3</revision>
  </properties>
  <dependencies>
    <dependency><version>1.2.3</version></dependency>
  </dependencies>
</project>"#;
        let mut document = XmlString::new(pom);

        assert_eq!(document.extract("project/version").unwrap(), Some("${revision}"));
        document.replace("project/properties/revision", "1.2.4").unwrap();

        assert_eq!(
            document.to_string(),
            pom.replacen("<revision>1.2.3</revision>", "<revision>1.2.4</revision>", 1)
        );
    }
}
