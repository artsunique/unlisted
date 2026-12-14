//! The Mac app: Tauri commands over fdb-core. Every command takes the state lock, loads, changes, saves.

use fdb_core::mailer::{self, keychain, SmtpMailer, SmtpSettings};
use fdb_core::person::{self, ProfileInput};
use fdb_core::state::State;
use fdb_core::storage::{Store, LOCK_WAIT};
use fdb_core::{clock, laws, outbox, tracker, Oops};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

struct App {
    store: Store,
}

type Res<T> = Result<T, String>;

fn err(e: Oops) -> String {
    e.0
}

impl App {
    /// Load, change and save the state while holding the lock.
    fn with_state<T>(&self, change: impl FnOnce(&Store, &mut State) -> Result<T, Oops>) -> Res<T> {
        let _lock = self.store.lock(LOCK_WAIT).map_err(err)?;
        let mut state = self.store.load().map_err(err)?;
        if state.brokers.is_empty() {
            tracker::load_bundled(&mut state);
        }
        let out = change(&self.store, &mut state).map_err(err)?;
        self.store.save(&state).map_err(err)?;
        if self.store.outbox().map(|d| d.join("send.html").exists()).unwrap_or(false) {
            let _ = outbox::write_send_page(&self.store, &state); // never offers a letter that already went
        }
        Ok(out)
    }

    fn settings_file(&self) -> std::path::PathBuf {
        self.store.home().join("smtp.json")
    }
    fn smtp(&self) -> SmtpSettings {
        std::fs::read_to_string(self.settings_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
}

#[derive(Serialize)]
struct Place {
    key: &'static str,
    label: &'static str,
}

#[tauri::command]
fn overview(app: tauri::State<App>) -> Res<Value> {
    let smtp = app.smtp();
    app.with_state(|_, state| {
        let saved = match &state.profile {
            Some(p) => keychain::load(&mailer::login(&smtp, p)).map(|p| p.is_some()).unwrap_or(false),
            None => false,
        };
        let host = state.profile.as_ref().map(|p| smtp.resolve(&p.email).map(|(h, port, user)| json!({"host": h, "port": port, "user": user})));
        Ok(json!({
            "home": app.store.home().display().to_string(),
            "profile": state.profile,
            "places": laws::PLACES.iter().map(|(key, label, _)| Place { key, label }).collect::<Vec<_>>(),
            "regions": laws::BROKER_REGIONS.iter().map(|(n, _)| *n).chain(["Region unspecified", "All brokers"]).collect::<Vec<_>>(),
            "law": state.profile.as_ref().map(person::law_of),
            "deadline_days": state.profile.as_ref().map(|p| laws::deadline_days(person::law_of(p))),
            "status": tracker::status(state, clock::now()),
            "smtp": smtp,
            "smtp_resolved": match host { Some(Ok(v)) => v, Some(Err(e)) => json!({"error": e.0}), None => Value::Null },
            "password_saved": saved,
            "batch": tracker::BATCH,
        }))
    })
}

#[tauri::command]
fn save_profile(app: tauri::State<App>, input: ProfileInput) -> Res<Value> {
    app.with_state(|store, state| {
        let profile = person::set_profile(&input)?;
        state.profile = Some(profile.clone());
        let rewritten = tracker::redraft(store, state, clock::now())?;
        Ok(json!({"profile": profile, "rewritten": rewritten}))
    })
}

#[tauri::command]
fn brokers(app: tauri::State<App>, region: String, text: String) -> Res<Value> {
    app.with_state(|_, state| {
        let want = text.trim().to_lowercase();
        let asked: std::collections::HashMap<&str, Value> = state.requests.values().map(|r| (r.broker.as_str(), json!(r.state))).collect();
        let place = state.profile.as_ref().map(|p| p.place.clone());
        let mut rows: Vec<Value> = state
            .brokers
            .iter()
            .filter(|(k, b)| !k.starts_with("app-") && b.same_as.is_none() && b.name.to_lowercase().contains(&want))
            .filter(|(_, b)| match region.as_str() {
                "All brokers" | "" => true,
                "Region unspecified" => b.regions().is_empty(),
                r => b.regions().contains(&r),
            })
            .map(|(k, b)| {
                json!({
                    "key": k, "name": b.name, "email": b.email, "form": b.form_url(), "regions": b.regions(),
                    "for_you": place.as_deref().map(|p| b.covers(p)).unwrap_or(true),
                    "business": b.business,
                    "status": if state.skip.contains(k) { json!("skipped") } else { asked.get(k.as_str()).cloned().unwrap_or(json!("")) },
                })
            })
            .collect();
        rows.sort_by_key(|r| r["name"].as_str().unwrap_or("").to_lowercase());
        let total = rows.len();
        rows.truncate(500);
        Ok(json!({"total": total, "rows": rows}))
    })
}

#[tauri::command]
fn write_letters(app: tauri::State<App>, region: String, text: String) -> Res<Vec<String>> {
    app.with_state(|store, state| {
        let region = (!region.is_empty() && region != "All brokers").then_some(region.as_str());
        let made = tracker::prepare(store, state, tracker::BATCH, &text, region, clock::now())?;
        if made.is_empty() {
            return Err(Oops::new("E_NO_NEW_LETTERS"));
        }
        Ok(made)
    })
}

#[tauri::command]
fn requests(app: tauri::State<App>, text: String) -> Res<Vec<tracker::Row>> {
    app.with_state(|_, state| Ok(tracker::listing(state, &text)))
}

#[tauri::command]
fn request(app: tauri::State<App>, reference: String) -> Res<Value> {
    app.with_state(|_, state| {
        let r = state.requests.get(&reference).ok_or_else(|| Oops::new("E_UNKNOWN_REF"))?;
        let b = state.brokers.get(&r.broker).cloned().unwrap_or_default();
        let from = state.profile.as_ref().map(|p| person::for_broker(p, &b.name).email).unwrap_or_default();
        Ok(json!({"request": r, "state_words": r.state.words(), "broker": b, "from": from, "form": b.form_url()}))
    })
}

#[tauri::command]
fn skip_broker(app: tauri::State<App>, key: String, undo: bool) -> Res<()> {
    app.with_state(|_, state| {
        tracker::skip(state, &key, undo);
        Ok(())
    })
}

#[tauri::command]
fn mark_sent(app: tauri::State<App>, references: Vec<String>) -> Res<usize> {
    app.with_state(|_, state| {
        for r in &references {
            tracker::mark_sent(state, r, clock::now())?;
        }
        Ok(references.len())
    })
}

#[tauri::command]
fn open_send_page(app: tauri::State<App>) -> Res<String> {
    let path = app.with_state(|store, state| outbox::write_send_page(store, state))?;
    std::process::Command::new("open").arg(&path).spawn().map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
fn open_outbox(app: tauri::State<App>) -> Res<()> {
    let dir = app.store.outbox().map_err(err)?;
    std::process::Command::new("open").arg(dir).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

/// A web link from the help pages, opened in the default browser. Only https.
#[tauri::command]
fn open_url(url: String) -> Res<()> {
    if !url.starts_with("https://") {
        return Err("Only https links open.".into());
    }
    std::process::Command::new("open").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_smtp(app: tauri::State<App>, settings: SmtpSettings) -> Res<()> {
    std::fs::write(app.settings_file(), serde_json::to_string_pretty(&settings).unwrap()).map_err(|e| e.to_string())
}

#[tauri::command]
fn forget_password(app: tauri::State<App>) -> Res<()> {
    let smtp = app.smtp();
    let profile = app.store.load().map_err(err)?.profile.ok_or("E_NEED_PROFILE")?;
    keychain::forget(&mailer::login(&smtp, &profile)).map_err(err)
}

/// Send up to 20 waiting letters. The password is the one typed now, or the keychain's if none is typed.
/// With `remember`, a typed password is stored in the keychain once the server has accepted it.
#[tauri::command]
async fn send_letters(app: tauri::State<'_, App>, password: String, remember: bool) -> Res<mailer::SendReport> {
    let store = app.store.clone();
    let smtp = app.smtp();
    tauri::async_runtime::spawn_blocking(move || -> Res<mailer::SendReport> {
        let _lock = store.lock(LOCK_WAIT).map_err(err)?;
        let mut state = store.load().map_err(err)?;
        let profile = state.need_profile().map_err(err)?.clone();
        let login = mailer::login(&smtp, &profile);
        let password = if password.is_empty() {
            keychain::load(&login).map_err(err)?.ok_or("E_NO_PASSWORD")?
        } else {
            password
        };
        let mut server = SmtpMailer::connect(&smtp, &profile.email, &password).map_err(err)?;
        server.check().map_err(|e| mailer::explain(&e))?;
        if remember {
            keychain::save(&login, &password).map_err(err)?;
        }
        let report = mailer::send_all(&store, &mut state, &mut server, tracker::BATCH, Duration::from_secs(2)).map_err(err)?;
        let _ = outbox::write_send_page(&store, &state);
        Ok(report)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = Store::open(Store::default_home()).expect("cannot open the app's folder");
    tauri::Builder::default()
        .manage(App { store })
        .invoke_handler(tauri::generate_handler![
            overview,
            save_profile,
            brokers,
            write_letters,
            requests,
            request,
            skip_broker,
            mark_sent,
            open_send_page,
            open_outbox,
            open_url,
            save_smtp,
            forget_password,
            send_letters
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
