//! Drafts on disk (.eml, as outbound.write_draft) and the send page (send.html, as pages.write_send_page).

use crate::{state::State, storage::Store, tracker, Oops};
use std::fs;

/// RFC 2047 for a header value that is not plain ASCII.
fn header_value(value: &str) -> String {
    if value.is_ascii() {
        return value.to_string();
    }
    // One encoded word per run of up to 45 bytes, never splitting a character.
    let mut words = Vec::new();
    let mut chunk = String::new();
    for c in value.chars() {
        if chunk.len() + c.len_utf8() > 45 {
            words.push(std::mem::take(&mut chunk));
        }
        chunk.push(c);
    }
    if !chunk.is_empty() {
        words.push(chunk);
    }
    words.iter().map(|w| format!("=?utf-8?b?{}?=", base64(w.as_bytes()))).collect::<Vec<_>>().join("\r\n ")
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Fold an ASCII header at spaces so no line is longer than 78 characters.
fn fold(name: &str, value: &str) -> String {
    let mut lines = vec![format!("{name}:")];
    for word in value.split(' ') {
        let last = lines.last_mut().unwrap();
        if last.len() + 1 + word.len() > 78 && last.len() > name.len() + 1 {
            lines.push(format!(" {word}"));
        } else {
            last.push(' ');
            last.push_str(word);
        }
    }
    lines.join("\n")
}

/// The draft as a plain-text .eml, 8bit, with no quoted-printable "=" breaks (issue 53 of the Python tool).
pub fn make_eml(from: &str, to: &str, subject: &str, body: &str) -> String {
    let subject = if subject.is_ascii() { fold("Subject", subject) } else { format!("Subject: {}", header_value(subject).replace("\r\n", "\n")) };
    let mut body = body.replace("\r\n", "\n");
    if !body.ends_with('\n') {
        body.push('\n');
    }
    format!(
        "From: {from}\nTo: {to}\n{subject}\nContent-Type: text/plain; charset=\"utf-8\"\nContent-Transfer-Encoding: 8bit\nMIME-Version: 1.0\n\n{body}"
    )
}

pub fn write_draft(store: &Store, from: &str, to: &str, subject: &str, body: &str, reference: &str, label: &str) -> Result<String, Oops> {
    let path = store.outbox()?.join(format!("{reference}-{label}.eml"));
    fs::write(&path, make_eml(from, to, subject, body)).map_err(|e| Oops::new(e.to_string()))?;
    Ok(path.display().to_string())
}

fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

fn q(text: &str) -> String {
    urlencoding::encode(text).into_owned()
}

pub const MAILTO_LIMIT: usize = 1900;

/// The link behind "Open in my mail app", and whether the letter has to be pasted in by hand.
pub fn mail_link(to: &str, subject: &str, body: &str) -> (String, bool) {
    let full = format!("mailto:{}?subject={}&body={}", q(to), q(subject), q(body));
    if full.len() <= MAILTO_LIMIT {
        (full, false)
    } else {
        (format!("mailto:{}?subject={}", q(to), q(subject)), true)
    }
}

pub fn gmail_link(to: &str, subject: &str, body: &str) -> String {
    format!("https://mail.google.com/mail/?view=cm&fs=1&to={}&su={}&body={}", q(to), q(subject), q(body))
}

const COPY_SCRIPT: &str = r#"<script>document.addEventListener("click",function(e){var b=e.target,v=b.getAttribute&&b.getAttribute("data-copy");if(v===null||v===undefined)return;function done(){b.textContent="Copied"}function old(){var t=document.createElement("textarea");t.value=v;t.setAttribute("readonly","");t.style.position="fixed";t.style.top="0";t.style.opacity="0";document.body.appendChild(t);t.select();var ok=false;try{ok=document.execCommand("copy")}catch(x){}document.body.removeChild(t);if(ok)done();else b.textContent="Could not copy. Select the text below."}if(navigator.clipboard&&navigator.clipboard.writeText)navigator.clipboard.writeText(v).then(done,old);else old();});</script>"#;

const STYLE: &str = "<style>html{background:#fff;color-scheme:light}body{background:#fff;color:#000;font:16px/1.5 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem}section{border-top:2px solid #000;padding:1rem 0}pre{white-space:pre-wrap;background:#f4f4f4;padding:1rem}small{font-weight:400;color:#555}.go,button{display:inline-block;margin:.2rem .3rem .2rem 0;padding:.5rem .8rem;border:2px solid #000;background:#fff;color:#000;text-decoration:none;font:inherit;cursor:pointer}.go{background:#000;color:#fff}</style>";

/// One page with every unsent email: a button that opens it in your mail program, and copy buttons.
pub fn send_page(state: &State) -> String {
    let items = tracker::unsent(state);
    let mut cards = String::new();
    for item in &items {
        let (link, paste) = mail_link(&item.to, &item.subject, &item.body);
        let own = if item.sender == state.profile.as_ref().map(|p| p.email.as_str()).unwrap_or("") {
            String::new()
        } else {
            format!("<p><b>From:</b> {0} <button data-copy=\"{0}\">Copy from address</button></p>", esc(&item.sender))
        };
        let kind = if item.label == "request" { String::new() } else { format!(" <small>{}</small>", esc(&item.label.replace(['-', '_'], " "))) };
        cards.push_str(&format!(
            "<section><h2>{} <small>{}</small>{}</h2>{}<p><a class=\"go\" href=\"{}\">Open in my mail app</a> <a class=\"go\" href=\"{}\" target=\"_blank\" rel=\"noopener\">Open in Gmail</a></p>{}<p>Or copy and paste: <button data-copy=\"{}\">Copy address</button> <button data-copy=\"{}\">Copy subject</button> <button data-copy=\"{}\">Copy letter</button></p><pre>{}</pre></section>",
            esc(&item.broker), esc(&item.reference), kind, own, esc(&link), esc(&gmail_link(&item.to, &item.subject, &item.body)),
            if paste { "<p><strong>This letter is too long for some mail apps to open in one go.</strong> If it opens empty, press Copy letter and paste it in.</p>" } else { "" },
            esc(&item.to), esc(&item.subject), esc(&item.body), esc(&item.body)
        ));
    }
    format!(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Letters to send</title>{STYLE}<h1>{} letters to send</h1><p>Each button opens a ready letter in your own email. Press send, then come back for the next one. If \"Open in my mail app\" does nothing, use the copy buttons and paste the letter into the mail you use in your browser. When you are done, mark them as sent in the app so the clock starts.</p>{cards}{COPY_SCRIPT}",
        items.len()
    )
}

pub fn write_send_page(store: &Store, state: &State) -> Result<String, Oops> {
    let path = store.outbox()?.join("send.html");
    fs::write(&path, send_page(state)).map_err(|e| Oops::new(e.to_string()))?;
    Ok(path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn b64() {
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64("ü".as_bytes()), "w7w=");
    }
    #[test]
    fn mailto_cut() {
        let (_, paste) = mail_link("a@b.c", "s", &"x".repeat(3000));
        assert!(paste);
    }
}
