use super::*;
use serde_json::json;

#[test]
fn preserves_provider_links_and_result_positions() {
    let url = "https://static.klipy.com/ii/example.gif?delivery=A%2Fb&v=2";
    let response = json!({"result":true,"data":{"has_next":true,"data":[
        {"title":"Unavailable","file":{}},
        {"title":"Aurora","file":{"hd":{"gif":{"url":url,"size":129090}}}}
    ]}});
    let page = results(&client().unwrap(), &response).unwrap();
    assert!(page.more);
    assert_eq!(page.items.len(), 2);
    assert!(page.items[0].link().is_none());
    assert_eq!(page.items[1].link().unwrap().url(), url);
    for invalid in [
        "http://static.klipy.com/demo.gif",
        "https://static.klipy.com.example.org/demo.gif",
        "https://static.klipy.com/demo.html",
        "https://example.org/demo.gif",
        "https://static.klipy.com/demo.gif other",
        "https://static.klipy.com@localhost/demo.gif",
    ] {
        assert!(Link::parse(invalid).is_none());
    }
}
#[test]
fn search_terms_stay_in_the_search_parameter() {
    let term = "aurora & moon? #1&locale=ru";
    let url = endpoint(term, "fixture-only", 1).unwrap();
    assert_eq!(url.host_str(), Some("api.klipy.com"));
    assert!(url.fragment().is_none());
    let pairs: Vec<_> = url.query_pairs().collect();
    assert!(pairs.iter().any(|(k, v)| k == "q" && v == term));
    assert!(
        pairs
            .iter()
            .any(|(k, v)| k == "content_filter" && v == "high")
    );
    assert!(
        !pairs
            .iter()
            .any(|(k, _)| k == "locale" || k == "customer_id")
    );
    assert!(endpoint(&"x".repeat(81), "fixture-only", 1).is_err());
    let trending = trending_endpoint("fixture-only", 2).unwrap();
    assert_eq!(trending.host_str(), Some("api.klipy.com"));
    assert_eq!(trending.path(), "/api/v1/fixture-only/gifs/trending");
    let t_pairs: Vec<_> = trending.query_pairs().collect();
    assert!(t_pairs.iter().any(|(k, v)| k == "page" && v == "2"));
    assert!(
        t_pairs
            .iter()
            .any(|(k, v)| k == "content_filter" && v == "high")
    );
    assert!(!t_pairs.iter().any(|(k, _)| k == "q"));
}
#[tokio::test]
async fn bounded_fetch_rejects_bad_status_or_media() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    let server = MockServer::start().await;
    let local = Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .build()
        .unwrap();
    for (route, response, expected) in [
        (
            "/size",
            ResponseTemplate::new(200).set_body_raw(vec![0; 32], "image/gif"),
            TOO_LARGE,
        ),
        ("/limit", ResponseTemplate::new(429), RATE_LIMITED),
        (
            "/mime",
            ResponseTemplate::new(200).set_body_raw(vec![0; 9], "text/html"),
            INVALID,
        ),
        (
            "/redirect",
            ResponseTemplate::new(302).insert_header("Location", "https://example.org"),
            REQUEST_FAILED,
        ),
    ] {
        Mock::given(path(route))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        assert_eq!(
            fetch(&local, &format!("{}{route}", server.uri()), "image/gif", 16).await,
            Err(expected)
        );
    }
}

#[tokio::test]
#[ignore = "uses a configured KLIPY key for a single fixed search"]
async fn live_klipy() {
    let result = search("aurora".to_owned(), 1, None).await.unwrap();
    assert!(!result.items.is_empty());
    eprintln!(
        "{} KLIPY results, {} playable URLs",
        result.items.len(),
        result
            .items
            .iter()
            .filter(|item| item.link().is_some())
            .count()
    );
    let item = result.items[0].clone();
    let still = item.clone().poster().await.unwrap();
    assert!(still.original.is_none());
    let link = item.link().unwrap().clone();
    let ready = item.prepare(None).await.unwrap();
    assert!(matches!(&ready.data, transfer::Data::Link(sent) if sent==&link));
    assert!(link.play().await.unwrap().clip.is_some());
    assert!(ready.preview.clip.is_some());
}
