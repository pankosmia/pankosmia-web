use crate::utils::paths::{repo_metadata_path};
use boon::{Compiler, Schemas};
use crate::utils::files::load_json;
use crate::utils::burrito_api::checks::report_helpers::{ok_check_report, CheckReport};

// Run basic_shape checks first
pub(crate) fn check_metadata_validation(burrito_path: String) -> Vec<CheckReport> {
    let mut reports = vec![];
    let failed_report = |name: &str, comment: String| CheckReport {
        name: format!("Metadata:Validation:{}", name),
        path: burrito_path.clone(),
        success: false,
        comment: Some(comment),
        data: None,
    };
    let schema_path = match std::path::absolute(std::path::Path::new(
        "lib/app_resources/schema/scripture_burrito_metadata_schema/source_metadata.schema.json",
    )) {
        Ok(p) => p,
        Err(e) => {
            return vec![failed_report("SchemaPath", format!("Cannot resolve schema path: {}", e))]
        }
    };
    let schema_path_str = match schema_path.to_str() {
        Some(s) => s,
        None => {
            return vec![failed_report("SchemaPath", "Schema path is not valid UTF-8".to_string())]
        }
    };
    let mut schemas = Schemas::new();
    let mut compiler = Compiler::new();
    let sch_index = match compiler.compile(schema_path_str, &mut schemas) {
        Ok(i) => i,
        Err(e) => {
            return vec![failed_report("SchemaCompiles", format!("Cannot compile schema: {}", e))]
        }
    };
    let metadata_path = repo_metadata_path(&burrito_path);
    let metadata_json = match load_json(&metadata_path) {
        Ok(j) => j,
        Err(e) => {
            return vec![failed_report(
                "MetadataLoads",
                format!("Unable to load metadata from {}: {}", metadata_path, e),
            )]
        }
    };
    match schemas.validate(&metadata_json, sch_index) {
        Ok(_) => reports.push(ok_check_report(
            "Metadata:Validation".to_string(),
            burrito_path.clone(),
        )),
        Err(errors) => {
            reports.push(
                CheckReport {
                    name: "Metadata:Validation:Validates".to_string(),
                    path: burrito_path.clone(),
                    success: false,
                    comment: Some("Metadata is not schema valid".to_string()),
                    data: Some(vec!(format!("{}", errors.detailed_output()))),
                }
            );
        }
    }

    reports
}
