use handlebars::Handlebars;
use std::fs;
use std::io::Read;

pub struct TemplateRenderer {
    handlebars: Handlebars,
}

impl TemplateRenderer {
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.register_template_string("api_controller", include_str!("../templates/api_controller.hbs"))
            .expect("Error loading template");
        Self { handlebars }
    }

    pub fn render(&self, template_name: &str, data: &serde_json::Value) -> Result<String, Box<dyn std::error::Error>> {
        self.handlebars.render(template_name, data)
    }
}
