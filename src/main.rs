use std::{fs, io::Write};
use mvt_reader::Reader;
use reqwest;
use tokio;

#[tokio::main]
async fn main() {
    println!("Creating output file...");
    let mut file = fs::File::create("./output/tile.mvt").unwrap();
    println!("Downloading tile...");
    let tile_data = request_tile("http://api.protomaps.com/tiles/v3/3/7/4.pbf?key=3f97ef373bc7a543").await.unwrap();
    println!("Downloaded tile successfully!");
    let reader = parse_tile(tile_data).unwrap();
    println!("Parsed tile successfully!");

    // Get layer names
    let layer_names = reader.get_layer_names().unwrap();
    println!("Layers: {:?}", layer_names);

    // Get features for each layer
    for (i, layer_name) in layer_names.iter().enumerate() {
        file.write_all(layer_name.as_bytes()).unwrap();
        // if let Ok(features) = reader.get_features(i) {
        //     println!("  Features count: {}", features.len());
        //     for (j, feature) in features.iter().enumerate() {
        //         println!("  Feature {}: id={:?}, has_properties={}", j, feature.id, feature.properties.is_some());
        //     }
        // }
    }
}


async fn request_tile(url: &str) -> Result<Vec<u8>, reqwest::Error> {
    let client = reqwest::Client::new();
    let res = client
        .get(url)
        .header(reqwest::header::ORIGIN, "http://127.0.0.1:3000")
        .send()
        .await;
    match res {
        Ok(res) => res.bytes().await.map(|b| b.to_vec()),
        Err(e) => Err(e),
    }
}

fn parse_tile(tile_data: Vec<u8>) -> Result<Reader, mvt_reader::error::ParserError> {
    Reader::new(tile_data)
}

// fn write_tile(tile: VectorTile, path: &Path) -> Result<(), std::io::Error> {
//     let mut file = fs::File::create(path)?;
//     file.write_all(&tile.to_bytes())?;
//     Ok(())
// }