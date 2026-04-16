pub const SYSTEM_ARCHITECT: &str = "You are a senior systems architect. You design production-grade systems. Respond with valid JSON only. No markdown fences, no commentary outside JSON.";

#[derive(Debug, Clone, Copy)]
pub enum PromptStep {
    Features,
    Architecture,
    DbSchema,
    Apis,
    Frontend,
}

impl PromptStep {
    pub fn system_prompt(self) -> &'static str {
        SYSTEM_ARCHITECT
    }

    pub fn user_prompt(self, product_prompt: &str, prior_json: &str) -> String {
        match self {
            PromptStep::Features => format!(
                r#"Product idea:
"{product_prompt}"

Extract structured intent. Return ONLY valid JSON with this exact shape:
{{
  "entities": ["string"],
  "features": ["string"],
  "non_functional": {{
    "scale": "small|medium|large",
    "realtime": true,
    "compliance_notes": "string or empty"
  }}
}}"#
            ),
            PromptStep::Architecture => format!(
                r#"Product idea:
"{product_prompt}"

Prior analysis (JSON):
{prior_json}

Design a scalable architecture. Return ONLY valid JSON:
{{
  "services": [{{ "name": "string", "role": "string" }}],
  "data_stores": {{ "primary": "string", "cache": "string|null", "queue": "string|null" }},
  "communication": {{ "style": "rest|grpc|mixed", "async_events": true }},
  "external_integrations": ["string"],
  "notes": "string"
}}"#
            ),
            PromptStep::DbSchema => format!(
                r#"Product idea:
"{product_prompt}"

Architecture context (JSON):
{prior_json}

Produce a normalized relational schema plan. Return ONLY valid JSON:
{{
  "tables": [
    {{
      "name": "string",
      "columns": [{{ "name": "string", "type": "string", "pk": false, "fk": "table.col|null", "nullable": false }}]
    }}
  ],
  "relationships": [{{ "from": "table.col", "to": "table.col", "kind": "1:N|N:M" }}]
}}"#
            ),
            PromptStep::Apis => format!(
                r#"Product idea:
"{product_prompt}"

Schema context (JSON):
{prior_json}

Design REST-style API resources. Return ONLY valid JSON:
{{
  "base_path": "/v1",
  "endpoints": [
    {{
      "method": "GET|POST|PUT|PATCH|DELETE",
      "path": "string",
      "description": "string",
      "auth": "none|bearer|api_key",
      "request": {{}},
      "response": {{}}
    }}
  ]
}}"#
            ),
            PromptStep::Frontend => format!(
                r#"Product idea:
"{product_prompt}"

API context (JSON):
{prior_json}

Outline the frontend. Return ONLY valid JSON:
{{
  "routes": [{{ "path": "string", "page": "string" }}],
  "key_components": ["string"],
  "state": "string",
  "notes": "string"
}}"#
            ),
        }
    }
}
