use std::env;
use std::fs;
use std::path::PathBuf;
use tera::{Context, Tera};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let online_user = args.iter().position(|a| a == "-o").and_then(|i| args.get(i + 1));
    let doc_name = args.iter().position(|a| a == "-d").and_then(|i| args.get(i + 1));
    let couchdb_url = args
        .iter()
        .position(|a| a == "-u")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| env::var("COUCHDB_URL").ok())
        .map(|u| u.trim().trim_end_matches('/').to_string())
        .filter(|u| !u.is_empty());
    let password = args
        .iter()
        .position(|a| a == "-p")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| env::var("COUCHDB_PASSWORD").ok())
        .filter(|p| !p.is_empty());

    let config_path = if let Some(user) = online_user {
        let couchdb_url = couchdb_url.ok_or(
            "no CouchDB server: pass -u <url> or set COUCHDB_URL (e.g. https://couchdb.example.com)",
        )?;
        let hex: String = user.bytes().map(|b| format!("{:02x}", b)).collect();
        let db = format!("userdb-{}", hex);
        let default_doc = "page".to_string();
        let doc = doc_name.unwrap_or(&default_doc);
        let url = format!("{}/{}/{}", couchdb_url, db, doc);

        println!("Fetching document '{}' from: {}", doc, url);

        let mut request = ureq::get(&url);
        if let Some(password) = &password {
            let credentials = base64_encode(format!("{}:{}", user, password).as_bytes());
            request = request.set("Authorization", &format!("Basic {}", credentials));
        }

        match request.call() {
            Ok(response) => {
                let mut config: serde_json::Value = response.into_json()?;

                if let Some(obj) = config.as_object_mut() {
                    obj.retain(|k, _| !k.starts_with('_'));
                    obj.remove("type");
                    obj.remove("template_version");
                }

                let path = PathBuf::from("page.json");
                fs::write(&path, serde_json::to_string_pretty(&config)?)?;
                println!("Saved config to: {}", path.display());
                path
            }
            Err(e) => {
                return Err(format!("fetching {} failed: {}", url, e).into());
            }
        }
    } else {
        env::args()
            .nth(1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("page.json"))
    };

    let raw = fs::read_to_string(&config_path).map_err(|e| {
        format!(
            "no page file {} ({}): pass -o <user> with -u <url> or COUCHDB_URL, or give a page.json path",
            config_path.display(),
            e
        )
    })?;
    let cfg: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("{} is not valid JSON: {}", config_path.display(), e))?;
    let source = config_path.display().to_string();

    let mut tera = Tera::default();
    tera.add_raw_template(
        "index.html.tera",
        include_str!("../templates/index.html.tera"),
    )?;

    let sections = build_sections(&cfg);

    let mut ctx = Context::new();
    ctx.insert("cfg", &cfg);
    ctx.insert("sections", &sections);

    let html = tera.render("index.html.tera", &ctx)?;
    fs::create_dir_all("public")?;
    fs::write("public/index.html", html)?;
    fs::write(
        "index.html",
        "<!DOCTYPE html>\n<html><head><meta http-equiv=\"refresh\" content=\"0;url=public/index.html\"><title>Redirect</title></head><body><a href=\"public/index.html\">public/index.html</a></body></html>\n",
    )?;

    println!("Generated public/index.html from {}", source);
    Ok(())
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

const FRAME_KEYS: [&str; 3] = ["header", "contact", "footer"];

fn section_id(key: &str) -> String {
    key.to_lowercase().replace(' ', "-")
}

fn order_list(val: &serde_json::Value) -> Vec<String> {
    val.get("@order")
        .and_then(|v| v.as_array())
        .map(|list| list.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn apply_order<T>(mut found: Vec<(String, T)>, order: &[String]) -> Vec<(String, T)> {
    let mut sorted: Vec<(String, T)> = Vec::new();
    for name in order {
        if let Some(pos) = found.iter().position(|(key, _)| key == name) {
            sorted.push(found.remove(pos));
        }
    }
    found.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    sorted.extend(found);
    sorted
}

fn sort_cards(items: &[serde_json::Value], order: &[String]) -> serde_json::Value {
    let named: Vec<(String, serde_json::Value)> = items
        .iter()
        .map(|item| {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            (name, item.clone())
        })
        .collect();
    serde_json::Value::Array(apply_order(named, order).into_iter().map(|(_, item)| item).collect())
}

fn section_value(val: &serde_json::Value) -> serde_json::Value {
    if let Some(items) = val.as_array() {
        return sort_cards(items, &[]);
    }
    if let Some(items) = val.get("items").and_then(|v| v.as_array()) {
        return sort_cards(items, &order_list(val));
    }
    val.clone()
}

fn build_sections(cfg: &serde_json::Value) -> Vec<serde_json::Value> {
    let Some(obj) = cfg.as_object() else {
        return Vec::new();
    };

    let mut found: Vec<(String, serde_json::Value)> = Vec::new();
    for (key, val) in obj {
        if key.starts_with('@') || FRAME_KEYS.contains(&key.as_str()) {
            continue;
        }
        if key == "groups" {
            for group in val.as_array().into_iter().flatten() {
                let name = group
                    .get("id")
                    .or_else(|| group.get("label"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Services")
                    .to_string();
                found.push((name, section_value(group)));
            }
        } else if val.is_array() || val.is_object() {
            found.push((key.clone(), section_value(val)));
        }
    }

    apply_order(found, &order_list(cfg))
        .into_iter()
        .map(|(key, val)| serde_json::json!({ "key": key, "id": section_id(&key), "val": val }))
        .collect()
}
