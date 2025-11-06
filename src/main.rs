use prow_client::client::*;

#[tokio::main]
async fn main() {
    let srv = "https://prow.k8s.io";
    let client = reqwest::Client::new();
    let config = ClientConfig {
        username: "rikatz".to_string(),
        organization: "".to_string(),
        repository: "gateway-api".to_string(),
    };
    let cl = prow_client::client::ProwClient::new(client, srv.to_string(), config);

    cl.get_filtered_pipelines().await;
}
