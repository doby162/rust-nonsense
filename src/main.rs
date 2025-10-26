use serde_derive::Deserialize;
use serde_derive::Serialize;
use std::fs::File;
use std::path::Path;
use warp::Filter;

#[derive(Default, Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    #[serde(rename = "features")]
    pub features: Vec<Feature>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type")]
pub enum Geometry {
    Polygon{ coordinates: Vec<Vec<Vec<f64>>> },
    MultiPolygon{ coordinates: Vec<Vec<Vec<Vec<f64>>>> },
}

#[tokio::main]
async fn main() {
    let file_path = Path::new("National_Security_UAS_Flight_Restrictions.geojson");
    // let file_path = Path::new("test.geojson");
    let file = File::open(file_path).expect("file not found");
    let root: Root = serde_json::from_reader(file).expect("REASON");

    // let hit = check_coords(0.5, 0.5, &root);
    // println!("hit expected: {}", hit);
    // let hit2 = check_coords(50.5, 50.5, &root);
    // println!("hit not expected expected: {}", hit2);
    //
    // println!("Hello, world!");


    let hello = warp::path!("check" / f64 / f64)
        .map(move |lat, lon| {
            let rut = root.clone();
            format!("Hello, {}!", check_coords(lat, lon, &rut))
        });

    warp::serve(hello)
        .run(([127, 0, 0, 1], 3030))
        .await;
}

fn ray_cast(latitude: f64, longitude: f64, outer_coords: Vec<Vec<Vec<f64>>>) -> bool {
    let coords = &outer_coords[0];
    let lat_index = 0;
    let lon_index = 1;
    let n = coords.len();

    if n < 3 {
        //  a polygon needs 3 vertices
        return false;
    }

    let mut inside = false;
    let mut p1 = &coords[0];

    for i in 0..n {
        let p2 = &coords[i%n]; // connect back to the first  point for the last edge

        // Check if the ray from lat/lon intersects the edge (p1, p2)
        if ((p1[lat_index] <= latitude && latitude < p2[lat_index]) || (p2[lat_index] <= latitude && latitude < p1[lat_index])) &&
            (longitude < (p2[lon_index]-p1[lon_index])*(latitude-p1[lat_index])/(p2[lat_index]-p1[lat_index])+p1[lon_index]) {
            inside = !inside;
        }
        p1 = p2
    }
 inside
}

fn check_coords(latitude: f64, longitude: f64, root: &Root) -> bool {
    root.features.iter().any(|feature| {
        match &feature.geometry {
            Geometry::Polygon { coordinates } => {
                ray_cast(latitude, longitude, coordinates.clone())
            }
            Geometry::MultiPolygon {  coordinates } => {
                coordinates.iter().any(|coordinates| {
                    ray_cast(latitude, longitude, coordinates.clone())
                })
            }
        }
    })
}