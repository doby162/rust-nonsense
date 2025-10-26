use std::any::Any;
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
    // let file_path = Path::new("National_Security_UAS_Flight_Restrictions.geojson");
    let file_path = Path::new("test.geojson");
    let file = File::open(file_path).expect("file not found");
    let root: Root = serde_json::from_reader(file).expect("REASON");

    let hit = check_coords(0.5, 0.5, &root);
    println!("hit expected: {}", hit);
    let hit2 = check_coords(50.5, 50.5, &root);
    println!("hit not expected expected: {}", hit2);

    println!("Hello, world!");
}

fn ray_cast(latitude: f64, longitude: f64, outer_coords: Vec<Vec<Vec<Value>>>) -> bool {
    let coords = &outer_coords[0];
    // println!("coords: {:?}", coords);
    // println!("latitude: {}, longitude: {}, coords: {}", latitude, longitude, coords.len());


 return false
}

fn check_coords(latitude: f64, longitude: f64, root: &Root) -> bool {
    root.features.iter().any(|feature| {
        match &feature.geometry {
            Geometry::A(polygon) => {
                println!("polygon");
                println!("type: {}", polygon.type_field);
                return ray_cast(latitude, longitude, polygon.coordinates.clone());
            }
            Geometry::B(multi_polygon) => {
                println!("multi_polygon");
                println!("type: {}", multi_polygon.type_field);
                multi_polygon.coordinates.iter().any(|coords| {
                    return ray_cast(latitude, longitude, coords.clone());
                });
            }
        }
        return false
    })
}