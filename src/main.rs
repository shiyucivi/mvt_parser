use std::{fs, io::Write};
use mvt_reader::Reader;
use reqwest;
use tokio;

#[tokio::main]
async fn main() {
    let mut file = fs::File::create("./output/tile.mvt").unwrap();
    let tile_data = request_tile("http://api.protomaps.com/tiles/v3/3/7/4.pbf?key=3f97ef373bc7a543").await.unwrap();
    let reader = parse_tile(tile_data).unwrap();

    // Get layer names
    let layer_names = reader.get_layer_names().unwrap();
    println!("Layers: {:?}", layer_names);

    // Create output content
    let mut output = String::new();

    // Get features for each layer and build output
    for (i, layer_name) in layer_names.iter().enumerate() {
        output.push_str(&format!("Layer {}: {}\n", i, layer_name));

        if let Ok(features) = reader.get_features(i) {
            output.push_str(&format!("  Features count: {}\n", features.len()));

            for (j, feature) in features.iter().enumerate() {
                output.push_str(&format!("  Feature {}:\n", j));
                output.push_str(&format!("    ID: {:?}\n", feature.id.unwrap_or(0)));
                output.push_str(&format!("    Geometry: {:?}\n", feature.geometry));

                if let Some(props) = &feature.properties {
                    output.push_str("    Properties:\n");
                    for (key, value) in props.iter() {
                        output.push_str(&format!("      {}: {:?}\n", key, value));
                    }
                }
                output.push_str("\n");
            }
        }
        output.push_str("\n");
    }

    // Write to file
    file.write_all(output.as_bytes()).unwrap();
    println!("Data written to ./output/tile.mvt");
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