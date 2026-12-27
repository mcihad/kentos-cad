//! Writing an extension through the chat (docs/adr/yapay-zeka-mcp.md, 9523 §1). Its ten tools are over a third of what
//! every request says of the tools, and few chats want them: a chat begins with [`OPENS`] in their place. Called, it
//! says how an extension is written, and the turn has the ten from its next request on; the chat keeps them.

use kentos_agent::ToolSpec;
use kentos_headless::HeadlessError;
use kentos_headless::agent_tools::AUTHORING;
use serde_json::{Value, json};

use crate::app::App;

/// The tool in the place of the others.
pub(super) const OPENS: &str = "extension.write";

/// Its name in the panel.
pub(super) const TITLE: &str = "Eklenti yazma araçları";

/// How an extension is written with them, for the model.
const HOW: &str = "Araçlar sonraki isteğinden başlayarak sunulur. Yol: önce extension.sdk'yı oku; extension.blueprint ile \
                   iskeleti al, extension.workshop.write ile atölyeye yaz, isteğe göre değiştir, extension.verify (id \
                   ile) doğrula; sorun kalmayınca extension.workshop.review kullanıcının incelemesine açar. Kurmak ve \
                   yetki vermek kullanıcınındır. Kullanıcı kurduktan sonraki değişiklikleri extension.workshop.reload \
                   yükler; extension.workshop.preview kullanıcının gördüğünü (sekme, paneller, kapalı düğmenin nedeni), \
                   extension.report hata veren eklentinin nedenini söyler. extension.workshop.trial ve \
                   extension.workshop.reload senin yazdığın kodu bu bilgisayarda kullanıcının yetkisiyle çalıştırır: ayrı \
                   bir izindir, kullanıcı her birini onaylayabilir ya da kapatmış olabilir; sana sunulmuyorsa denemeyi ve \
                   yüklemeyi kullanıcıya bırak.";

pub(super) fn tool() -> ToolSpec {
    ToolSpec::new(
        OPENS,
        "Eklenti yazma araçlarını açar (rehber, iskelet, atölye, doğrulama, deneme, kuruluma açma, hata raporu) ve nasıl \
         yazılacağını söyler. Yalnız kullanıcı bir eklenti yazmanı, değiştirmeni ya da hata veren bir eklentiye bakmanı \
         isteyince çağır; kurulu eklentilerin komutları için gerekmez.",
        json!({ "type": "object", "properties": {}, "additionalProperties": false }),
    )
}

impl App {
    /// The model writes an extension: the turn is offered the tools and told how.
    pub(super) fn assistant_writes_extensions(&mut self) -> Result<Value, HeadlessError> {
        self.assistant.authoring = true;
        let tools = super::tool_specs(self);
        let opened: Vec<String> = tools
            .iter()
            .filter(|t| AUTHORING.contains(&t.name.as_str()))
            .map(|t| t.name.clone())
            .collect();
        if let Some(running) = &self.assistant.running {
            running.turn.offer(tools);
        }
        Ok(json!({ "opened": opened, "how": HOW }))
    }
}
