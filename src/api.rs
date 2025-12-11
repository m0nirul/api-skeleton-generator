mod templates;

use templates::TemplateRenderer;

pub struct Api {
    template_renderer: TemplateRenderer,
}

impl Api {
    pub fn new() -> Self {
        Self {
            template_renderer: TemplateRenderer::new(),
        }
    }

    pub fn generate(&self, data: &serde_json::Value) -> Result<String, Box<dyn std::error::Error>> {
        self.template_renderer.render("api_controller", data)
    }
}
