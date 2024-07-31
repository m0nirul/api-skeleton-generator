use handlebars::Handlebars;
use std::fs;
use std::io::Result;

pub struct TemplateRenderer {
    handlebars: Handlebars,
}

impl TemplateRenderer {
    pub fn new() -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.register_template_string("api_controller", include_str!("../templates/api_controller.hbs"))
            .unwrap();
        TemplateRenderer { handlebars }
    }

    pub fn render(&self, template_name: &str, data: &serde_json::Value) -> Result<String> {
        self.handlebars.render(template_name, data)
    }
}