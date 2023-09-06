use handlebars::Handlebars;
use serde_json::Value;
use std::fs;
use std::io;

pub struct TemplateRenderer {
    handlebars: Handlebars,
}

impl TemplateRenderer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut handlebars = Handlebars::new();
        handlebars.register_template_file("api_struct", "templates/api_struct.hbs")?;
        Ok(Self { handlebars })
    }

    pub fn render(&self, data: &Value) -> Result<String, Box<dyn std::error::Error>> {
        self.handlebars.render("api_struct", data)
    }
}

pub fn load_template(template_name: &str) -> Result<String, io::Error> {
    let contents = fs::read_to_string(format!("templates/{}.hbs", template_name))?;
    Ok(contents)
}