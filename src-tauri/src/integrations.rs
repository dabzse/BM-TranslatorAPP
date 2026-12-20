use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteFileInfo {
    pub id: String,
    pub label: String,
    pub extra: String,
}

fn run_curl(args: &[&str]) -> Result<String, String> {
    let output = Command::new("curl")
        .arg("-sS")
        .arg("--fail-with-body")
        .arg("-m")
        .arg("30")
        .args(args)
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if !output.status.success() {
        let detail = if !stdout.trim().is_empty() { stdout } else { stderr };
        return Err(format!("HTTP/curl error: {}", detail.trim()));
    }
    Ok(stdout)
}

fn run_curl_download(url: &str, auth_header: Option<&str>, dest_path: &str) -> Result<(), String> {
    let mut cmd = Command::new("curl");
    cmd.args(["-sSL", "--fail-with-body", "-m", "60"]);
    if let Some(auth) = auth_header {
        cmd.args(["-H", auth]);
    }
    cmd.args(["-o", dest_path, url]);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(format!("Download failed: {}", stderr.trim()));
    }
    Ok(())
}

// Crowdin API v2

pub fn test_crowdin(token: &str, project_id: &str) -> Result<String, String> {
    let clean_token = token.trim();
    let clean_pid = project_id.trim();
    if clean_token.is_empty() || clean_pid.is_empty() {
        return Err("Crowdin Token and Project ID are required".to_string());
    }
    let url = format!("https://api.crowdin.com/api/v2/projects/{}", clean_pid);
    let auth = format!("Authorization: Bearer {}", clean_token);
    let body = run_curl(&["-H", &auth, &url])?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let name = json["data"]["name"].as_str().unwrap_or(clean_pid);
    Ok(format!("OK: {}", name))
}

pub fn list_crowdin_files(token: &str, project_id: &str) -> Result<Vec<RemoteFileInfo>, String> {
    let url = format!(
        "https://api.crowdin.com/api/v2/projects/{}/files?limit=100",
        project_id.trim()
    );
    let auth = format!("Authorization: Bearer {}", token.trim());
    let body = run_curl(&["-H", &auth, &url])?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    if let Some(arr) = json["data"].as_array() {
        for item in arr {
            let d = &item["data"];
            let id = d["id"].as_i64().map(|v| v.to_string()).unwrap_or_default();
            let path = d["path"].as_str().or_else(|| d["name"].as_str()).unwrap_or("");
            let file_type = d["type"].as_str().unwrap_or("");
            if !id.is_empty() {
                out.push(RemoteFileInfo {
                    id,
                    label: path.to_string(),
                    extra: file_type.to_string(),
                });
            }
        }
    }
    Ok(out)
}

pub fn pull_crowdin_file(
    token: &str,
    project_id: &str,
    file_id: &str,
    target_lang: &str,
    dest_path: &str,
) -> Result<String, String> {
    let url = format!(
        "https://api.crowdin.com/api/v2/projects/{}/translations/builds/files/{}",
        project_id.trim(),
        file_id.trim()
    );
    let auth = format!("Authorization: Bearer {}", token.trim());
    let payload = serde_json::json!({ "targetLanguageId": target_lang.trim() }).to_string();
    let body = run_curl(&[
        "-X",
        "POST",
        "-H",
        &auth,
        "-H",
        "Content-Type: application/json",
        "-d",
        &payload,
        &url,
    ])?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let dl_url = json["data"]["url"]
        .as_str()
        .ok_or_else(|| "Crowdin did not return a download URL".to_string())?;

    run_curl_download(dl_url, None, dest_path)?;
    Ok(dest_path.to_string())
}

pub fn push_crowdin_file(
    token: &str,
    project_id: &str,
    file_id: &str,
    target_lang: &str,
    source_path: &str,
) -> Result<String, String> {
    let auth = format!("Authorization: Bearer {}", token.trim());
    let filename = std::path::Path::new(source_path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("translation.po");
    let fname_header = format!("Crowdin-API-FileName: {}", filename);

    // 1. Upload file to Crowdin storage
    let storage_body = run_curl(&[
        "-X",
        "POST",
        "-H",
        &auth,
        "-H",
        &fname_header,
        "-H",
        "Content-Type: application/octet-stream",
        "--data-binary",
        &format!("@{}", source_path),
        "https://api.crowdin.com/api/v2/storages",
    ])?;
    let storage_json: serde_json::Value =
        serde_json::from_str(&storage_body).map_err(|e| e.to_string())?;
    let storage_id = storage_json["data"]["id"]
        .as_i64()
        .ok_or_else(|| "Failed to get Crowdin storageId".to_string())?;

    // 2. Upload translation
    let file_id_num: i64 = file_id
        .trim()
        .parse()
        .map_err(|_| "Invalid Crowdin file_id".to_string())?;
    let upload_url = format!(
        "https://api.crowdin.com/api/v2/projects/{}/translations/{}",
        project_id.trim(),
        target_lang.trim()
    );
    let payload = serde_json::json!({
        "storageId": storage_id,
        "fileId": file_id_num
    })
    .to_string();

    run_curl(&[
        "-X",
        "POST",
        "-H",
        &auth,
        "-H",
        "Content-Type: application/json",
        "-d",
        &payload,
        &upload_url,
    ])?;

    Ok("Uploaded to Crowdin".to_string())
}

// Weblate REST API

fn normalize_weblate_base(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        "https://hosted.weblate.org".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn test_weblate(
    url: &str,
    token: &str,
    project: &str,
    component: &str,
) -> Result<String, String> {
    let base = normalize_weblate_base(url);
    let p = project.trim();
    let c = component.trim();
    if p.is_empty() || c.is_empty() {
        return Err("Weblate Project and Component slugs are required".to_string());
    }
    let endpoint = format!("{}/api/components/{}/{}/", base, p, c);
    let body = if token.trim().is_empty() {
        run_curl(&[&endpoint])?
    } else {
        let auth = format!("Authorization: Token {}", token.trim());
        run_curl(&["-H", &auth, &endpoint])?
    };
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let name = json["name"].as_str().unwrap_or(c);
    Ok(format!("OK: {}", name))
}

pub fn list_weblate_translations(
    url: &str,
    token: &str,
    project: &str,
    component: &str,
) -> Result<Vec<RemoteFileInfo>, String> {
    let base = normalize_weblate_base(url);
    let endpoint = format!(
        "{}/api/components/{}/{}/translations/",
        base,
        project.trim(),
        component.trim()
    );
    let body = if token.trim().is_empty() {
        run_curl(&[&endpoint])?
    } else {
        let auth = format!("Authorization: Token {}", token.trim());
        run_curl(&["-H", &auth, &endpoint])?
    };
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    if let Some(arr) = json["results"].as_array() {
        for item in arr {
            let code = item["language_code"].as_str().unwrap_or("");
            let fname = item["filename"].as_str().unwrap_or("");
            let pct = item["translated_percent"].as_f64().unwrap_or(0.0);
            if !code.is_empty() {
                out.push(RemoteFileInfo {
                    id: code.to_string(),
                    label: format!("{} ({})", code, fname),
                    extra: format!("{:.0}%", pct),
                });
            }
        }
    }
    Ok(out)
}

pub fn pull_weblate_file(
    url: &str,
    token: &str,
    project: &str,
    component: &str,
    lang_code: &str,
    dest_path: &str,
) -> Result<String, String> {
    let base = normalize_weblate_base(url);
    let endpoint = format!(
        "{}/api/translations/{}/{}/{}/file/",
        base,
        project.trim(),
        component.trim(),
        lang_code.trim()
    );
    let auth_header = if token.trim().is_empty() {
        None
    } else {
        Some(format!("Authorization: Token {}", token.trim()))
    };
    run_curl_download(&endpoint, auth_header.as_deref(), dest_path)?;
    Ok(dest_path.to_string())
}

pub fn push_weblate_file(
    url: &str,
    token: &str,
    project: &str,
    component: &str,
    lang_code: &str,
    source_path: &str,
) -> Result<String, String> {
    if token.trim().is_empty() {
        return Err("Weblate API Token is required for upload".to_string());
    }
    let base = normalize_weblate_base(url);
    let endpoint = format!(
        "{}/api/translations/{}/{}/{}/file/",
        base,
        project.trim(),
        component.trim(),
        lang_code.trim()
    );
    let auth = format!("Authorization: Token {}", token.trim());
    let file_arg = format!("file=@{}", source_path);
    run_curl(&[
        "-X",
        "POST",
        "-H",
        &auth,
        "-F",
        &file_arg,
        "-F",
        "method=translate",
        &endpoint,
    ])?;
    Ok("Uploaded to Weblate".to_string())
}
