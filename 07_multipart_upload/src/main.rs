use axum::{Router, http::StatusCode, response::IntoResponse, routing::post};
use axum_extra::extract::Multipart;
use tokio::{fs::File, io::AsyncWriteExt};

async fn upload(mut multipart: Multipart) -> impl IntoResponse {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap_or("file").to_string();
        let file_name = field.file_name().unwrap_or("upload.bin").to_string();
        let data = field.bytes().await.unwrap();

        let mut file = File::create(&file_name).await.unwrap();
        file.write_all(&data).await.unwrap();

        println!(
            "Uploaded field `{}` as file `{}` ({} bytes)",
            name,
            file_name,
            data.len()
        );
    }

    "Upload complete"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/upload", post(upload));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("07_multipart_upload -> POST http://127.0.0.1:3000/upload");

    axum::serve(listener, app).await.unwrap();
}
