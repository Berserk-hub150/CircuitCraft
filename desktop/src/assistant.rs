use super::*;
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

type Reply = Result<(String, Option<Sheet>), String>;
#[derive(Default)]
pub(super) struct Assistant {
    pub open: bool,
    pub preset: Option<&'static str>,
    prompt: String,
    model: String,
    online: bool,
    log: Vec<(String, String)>,
    pending: Option<Receiver<Reply>>,
    preview: Option<Sheet>,
    revision: u64,
}

fn endpoint() -> String {
    std::env::var("CIRCUITCRAFT_CHAT_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1/chat/completions".into())
}

/// Only chat turns go to the endpoint. Model output may propose a template,
/// never a shell command, file path, SPICE directive or project document.
fn chat(model: &str, turns: &[(String, String)]) -> Result<String, String> {
    if model.trim().is_empty() {
        return Err("Enter a model ID".into());
    }
    request(&endpoint(), model, turns)
}
fn request(url: &str, model: &str, turns: &[(String, String)]) -> Result<String, String> {
    let local = url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:");
    if !(url.starts_with("https://") || local)
        || url.contains(['@', '\\'])
        || url.chars().any(char::is_whitespace)
    {
        return Err("Use HTTPS or a loopback HTTP endpoint with port".into());
    }
    let mut messages = vec![
        json!({"role":"system","content":"Respond only in English. Answer circuit questions concisely. For a supported design request output ONLY one line: DESIGN low-pass 1 kHz, DESIGN high-pass 5 kHz, DESIGN divider 5 V to 3.3 V or DESIGN half-wave rectifier. Adapt numbers. Only first-order unloaded RC, two-resistor unloaded divider, fixed 50 Hz half-wave example. Explain unsupported requests instead. Never claim to run tools."}),
    ];
    for (role, text) in turns.iter().skip(turns.len().saturating_sub(9)) {
        messages.push(json!({"role":role,"content":text}));
    }
    let body = json!({"model":model.trim(),"messages":messages}).to_string();
    let key = std::env::var("CIRCUITCRAFT_CHAT_KEY").unwrap_or_default();
    if key.contains(['\r', '\n', '"', '\\']) {
        return Err("Invalid API key format".into());
    }
    let mut config = format!("data-binary = {}\n", json!(body));
    if !local && !key.is_empty() {
        config.push_str(&format!("header = \"Authorization: Bearer {key}\"\n"))
    }
    #[cfg(windows)]
    let mut cmd = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?)
            .join("System32/curl.exe"),
    );
    #[cfg(not(windows))]
    let mut cmd = Command::new("curl");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    if local {
        cmd.args(["--noproxy", "*"]);
    }
    let mut child = cmd
        .env_remove("CIRCUITCRAFT_CHAT_KEY")
        .args([
            "-q",
            "--silent",
            "--fail",
            "--globoff",
            "--max-time",
            "45",
            "--max-filesize",
            "262144",
            "-H",
            "Content-Type: application/json",
            "--config",
            "-",
            "--url",
            url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl: {e}"))?;
    child
        .stdin
        .take()
        .ok_or("No input pipe")?
        .write_all(config.as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Chat request failed (curl {}). Check endpoint, key and model.",
            out.status
        ));
    }
    let res: Value = serde_json::from_slice(&out.stdout).map_err(|_| "Expected JSON response")?;
    res["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_owned())
        .ok_or("Expected Chat Completions response".into())
}

fn answer(model: Option<String>, history: Vec<(String, String)>, engine: PathBuf) -> Reply {
    let prompt = if let Some(m) = model {
        let text = chat(&m, &history)?;
        let Some(p) = text.strip_prefix("DESIGN ") else {
            return Ok((text, None));
        };
        p.to_owned()
    } else {
        history.last().ok_or("No prompt")?.1.clone()
    };
    let s = design::design(&prompt)?;
    let result = design::verify(&s, &engine).unwrap_or_else(|e| format!("Unverified: {e}"));
    Ok((format!("{}\n{}\n{}", s.title, s.notes, result), Some(s)))
}

impl App {
    pub(super) fn component_presets(&mut self, ui: &mut egui::Ui, filter: &str) {
        egui::CollapsingHeader::new("Part presets (48)")
            .default_open(!filter.is_empty())
            .show(ui, |ui| {
                for (kind, values) in [
                    (
                        Kind::Resistor,
                        [
                            "10", "47", "100", "220", "330", "470", "1k", "2.2k", "4.7k", "10k",
                            "100k", "1meg",
                        ],
                    ),
                    (
                        Kind::Capacitor,
                        [
                            "10p", "22p", "100p", "1n", "4.7n", "10n", "100n", "220n", "1u", "10u",
                            "47u", "100u",
                        ],
                    ),
                    (
                        Kind::Inductor,
                        [
                            "100n", "470n", "1u", "2.2u", "4.7u", "10u", "22u", "47u", "100u",
                            "1m", "10m", "100m",
                        ],
                    ),
                    (
                        Kind::Voltage,
                        [
                            "DC 1.8",
                            "DC 3.3",
                            "DC 5",
                            "DC 9",
                            "DC 12",
                            "DC 24",
                            "DC 0 AC 1",
                            "SIN(0 1 50)",
                            "SIN(0 1 1k)",
                            "PULSE(0 3.3 0 1n 1n 500u 1m)",
                            "PULSE(0 5 0 1n 1n 5m 10m)",
                            "PULSE(0 1 0 1u 1u 1m 2m)",
                        ],
                    ),
                ] {
                    for value in values {
                        let label = format!("{} {value}", kind.name());
                        if label.to_lowercase().contains(filter)
                            && ui
                                .selectable_label(
                                    self.tool == Tool::Place(kind)
                                        && self.assistant.preset == Some(value),
                                    label,
                                )
                                .clicked()
                        {
                            self.set_tool(Tool::Place(kind));
                            self.assistant.preset = Some(value);
                        }
                    }
                }
            });
    }
    pub(super) fn assistant_window(&mut self, ctx: &egui::Context) {
        let a = &mut self.assistant;
        if let Some(rx) = &a.pending {
            match rx.try_recv() {
                Ok(reply) => {
                    a.pending = None;
                    let (msg, preview) = reply.unwrap_or_else(|e| (e, None));
                    a.log.push(("assistant".into(), msg));
                    a.preview = preview;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    a.pending = None;
                    a.log.push(("assistant".into(), "Assistant stopped".into()));
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(80))
                }
            }
        }
        let mut open = a.open;
        let mut apply = false;
        egui::Window::new("CircuitCraft Assistant").open(&mut open).default_width(430.).show(ctx,|ui|{
            ui.horizontal(|ui|{
                if ui.add_enabled(a.pending.is_none(),egui::Button::new("Offline design")).clicked(){a.online=false;a.log.clear();a.preview=None}
                if ui.add_enabled(a.pending.is_none(),egui::Button::new("Model chat")).clicked(){a.online=true;a.log.clear();a.preview=None}
            });
            if a.online{
                ui.label(format!("Send this chat to {}. No project attached.",endpoint()));
                ui.add(egui::TextEdit::singleline(&mut a.model).hint_text("Model ID"));
            }else{ui.label("Try “low-pass 1 kHz”, “high-pass 500 Hz”, “divider 5 V to 3.3 V” or “half-wave rectifier”.");}
            egui::ScrollArea::vertical().max_height(240.).stick_to_bottom(true).show(ui,|ui|{
                for (role,msg) in &a.log{ui.colored_label(if role=="user"{BLUE}else{GREEN},role);ui.label(msg);}
            });
            ui.add(egui::TextEdit::multiline(&mut a.prompt).desired_rows(2).desired_width(f32::INFINITY).char_limit(2048));
            if a.pending.is_some(){ui.spinner();return}
            ui.horizontal(|ui|{
                if ui.add_enabled(!a.prompt.trim().is_empty(),egui::Button::new("Send")).clicked(){
                    a.log.push(("user".into(),std::mem::take(&mut a.prompt)));
                    if a.log.len()>17{a.log.drain(..2);}
                    let history=a.log.clone();
                    let model=a.online.then(||a.model.clone());
                    let engine=PathBuf::from(&self.engine);
                    let (tx,rx)=mpsc::channel();
                    a.pending=Some(rx);
                    a.revision=self.revision;
                    a.preview=None;
                    std::thread::spawn(move||{let _=tx.send(answer(model,history,engine));});
                    ctx.request_repaint();
                }
                if ui.add_enabled(!a.online && self.parents.is_empty(),egui::Button::new("Repair preview")).clicked(){
                    let mut s=self.sheet.clone();
                    a.preview=None;
                    a.revision=self.revision;
                    let msg=match design::repair(&mut s){
                        Ok(changes) if !changes.is_empty()=>{
                            let mut report=changes.join("\n");
                            for issue in connect(&s).issues{report.push_str(&format!("\nRemaining: {}",issue.message))}
                            a.preview=Some(s);
                            report
                        }
                        Ok(_)=>"No automatic fixes. Check ERC for unresolved issues.".into(),
                        Err(e)=>e
                    };
                    a.log.push(("assistant".into(),msg));
                }
                if ui.button("Clear").clicked(){a.log.clear();a.preview=None}
            });
            if let Some(s)=&a.preview{
                ui.separator();
                ui.label(format!("{} • {} parts",s.title,s.components.len()));
                ui.label("Replaces the entire project as an unsaved copy. Save your work first. Ctrl+Z to undo.");
                if a.revision==self.revision{apply=ui.button("Apply preview").clicked()}else{ui.label("Project changed. Request a fresh preview.");}
            }
        });
        a.open = open;
        if apply {
            if let Some(s) = a.preview.take() {
                self.replace(s)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_adapter() {
        use std::io::{BufRead, BufReader, Read};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/v1/chat/completions",
            server.local_addr().unwrap()
        );
        let job = std::thread::spawn(move || {
            let (mut client, _) = server.accept().unwrap();
            let mut reader = BufReader::new(&client);
            let mut len = 0;
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line.trim().is_empty() {
                    break;
                }
                assert!(!line.to_lowercase().starts_with("authorization:"));
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    len = n.trim().parse().unwrap()
                }
            }
            let mut bytes = vec![0; len];
            reader.read_exact(&mut bytes).unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body["model"], "mock");
            assert_eq!(body["messages"][1]["content"], "filter");
            let reply =
                json!({"choices":[{"message":{"content":"DESIGN high-pass 500 Hz"}}]}).to_string();
            write!(
                client,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .unwrap();
        });
        let reply = request(&url, "mock", &[("user".into(), "filter".into())]).unwrap();
        assert_eq!(reply, "DESIGN high-pass 500 Hz");
        job.join().unwrap();
    }
}
