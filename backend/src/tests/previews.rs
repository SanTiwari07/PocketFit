use super::*;

const PREVIEW: &str = "/api/tryon";

#[tokio::test]
async fn marked_mock_never_uses_a_person_or_fabricates_a_result() {
    let app = app();
    let fields = [("consent", "true"), ("category", "top"), ("cache", "true")];
    let garment = jpeg(160, 192);
    let files = [("garment", "image/jpeg", garment.as_slice())];
    let submitted = form(&app, PREVIEW, "", &fields, &files).await;
    assert_eq!(submitted.status, 202);
    assert_eq!(submitted.json()["mode"], "mock");
    let id = submitted.json()["id"].as_str().unwrap().to_string();
    let path = format!("{PREVIEW}/{id}");
    let cookie = submitted.cookie();
    tokio::task::yield_now().await;
    let job = get(&app, &path, &cookie).await.json();
    assert_eq!(job["status"], "success");
    assert_eq!(job["mode"], "mock");
    assert!(job["image"].is_null() && job["timing"]["provider_ms"].is_null());
    get(&app, &path, "").await.error(404, "NOT_FOUND");
    get(&app, &format!("{path}/image"), &cookie)
        .await
        .error(404, "NOT_FOUND");
    let pair = [files[0], ("person", "image/jpeg", garment.as_slice())];
    form(&app, PREVIEW, &cookie, &fields, &pair)
        .await
        .error(422, "INVALID_INPUT");
    clear(&app, &cookie).await;
    get(&app, &path, &cookie).await.error(404, "NOT_FOUND");
}
