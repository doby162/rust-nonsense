use serde_derive::Deserialize;
use serde_derive::Serialize;
use serde_json::Value;
use std::fs::File;
use std::path::Path;

#[derive(Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    #[serde(rename = "features")]
    pub features: Vec<Feature>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Feature {
    pub properties: Properties,
    pub geometry: Geometry,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Properties {
    #[serde(rename = "OBJECTID")]
    pub objectid: i64,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Polygon {
    #[serde(rename = "type")]
    pub type_field: String, // polygon
    pub coordinates: Vec<Vec<Vec<Value>>>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiPolygon {
    #[serde(rename = "type")]
    pub type_field: String, // multiPolygon
    pub coordinates: Vec<Vec<Vec<Vec<Value>>>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Geometry {
    A(Polygon),
    B(MultiPolygon),
}

fn main() {
    let file_path = Path::new("National_Security_UAS_Flight_Restrictions.geojson");
    // let file_path = Path::new("test.geojson");
    let file = File::open(file_path).expect("file not found");
    let root: Root = serde_json::from_reader(file).expect("REASON");
    root.features.iter().for_each(|feature| {
        println!("{}", serde_json::to_string_pretty(&feature).unwrap());
    });

    println!("Hello, world!");
}
