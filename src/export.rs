use crate::model::{Diagram, Table};
use std::collections::HashMap;

pub fn export_markdown(diagram: &Diagram) -> String {
    let mut output = format!(
        "# {}\n\nDatabase: **{}**\n\n",
        diagram.name,
        diagram.database.label()
    );
    if !diagram.sql_header.trim().is_empty() {
        output.push_str(&format!("{}\n\n", diagram.sql_header.trim()));
    }
    for table in &diagram.tables {
        output.push_str(&format!("## {}\n\n", table.name));
        if !table.comment.trim().is_empty() {
            output.push_str(&format!("{}\n\n", table.comment));
        }
        output.push_str("| Column | Type | Constraints | Default | Description |\n");
        output.push_str("| --- | --- | --- | --- | --- |\n");
        for field in &table.fields {
            let mut constraints = Vec::new();
            if field.primary_key {
                constraints.push("PK");
            }
            if field.unique {
                constraints.push("UNIQUE");
            }
            if field.not_null {
                constraints.push("NOT NULL");
            }
            if field.auto_increment {
                constraints.push("AUTO INCREMENT");
            }
            output.push_str(&format!(
                "| {} | {}{} | {} | {} | {} |\n",
                markdown_cell(&field.name),
                markdown_cell(&field.data_type),
                if field.size.is_empty() {
                    String::new()
                } else {
                    format!("({})", markdown_cell(&field.size))
                },
                constraints.join(", "),
                markdown_cell(&field.default_value),
                markdown_cell(&field.comment),
            ));
        }
        if !table.indexes.is_empty() {
            output.push_str("### Indexes\n\n| Name | Columns | Unique |\n| --- | --- | --- |\n");
            for index in &table.indexes {
                output.push_str(&format!(
                    "| {} | {} | {} |\n",
                    markdown_cell(&index.name),
                    markdown_cell(&index.fields.join(", ")),
                    if index.unique { "Yes" } else { "No" }
                ));
            }
            output.push('\n');
        }
        output.push('\n');
    }
    if !diagram.enums.is_empty() {
        output.push_str("## Enums\n\n");
        for item in &diagram.enums {
            output.push_str(&format!(
                "- **{}**: {}\n",
                markdown_cell(&item.name),
                markdown_cell(&item.values.join(", "))
            ));
            if !item.comment.trim().is_empty() {
                output.push_str(&format!("  - {}\n", markdown_cell(&item.comment)));
            }
        }
        output.push('\n');
    }
    if !diagram.custom_types.is_empty() {
        output.push_str("## Custom types\n\n| Name | SQL type |\n| --- | --- |\n");
        for item in &diagram.custom_types {
            output.push_str(&format!(
                "| {} | {} |\n",
                markdown_cell(&item.name),
                markdown_cell(&item.sql_type)
            ));
        }
        output.push('\n');
    }
    if !diagram.views.is_empty() {
        output.push_str("## Views\n\n");
        for view in &diagram.views {
            output.push_str(&format!("### {}\n\n", markdown_cell(&view.name)));
            if view.materialized {
                output.push_str("Materialized view.\n\n");
            }
            output.push_str(&format!("```sql\n{}\n```\n\n", view.query.trim()));
        }
    }
    if !diagram.relationships.is_empty() {
        output.push_str("## Relationships\n\n| From | To | Type |\n| --- | --- | --- |\n");
        for relation in &diagram.relationships {
            let from = field_label(diagram, &relation.from_table, &relation.from_field);
            let to = field_label(diagram, &relation.to_table, &relation.to_field);
            output.push_str(&format!(
                "| {} | {} | {} |\n",
                markdown_cell(&from),
                markdown_cell(&to),
                relation.cardinality.label()
            ));
        }
        output.push('\n');
    }
    if !diagram.areas.is_empty() {
        output.push_str("## Subject areas\n\n");
        for area in &diagram.areas {
            output.push_str(&format!("- {}\n", markdown_cell(&area.name)));
        }
        output.push('\n');
    }
    if !diagram.notes.is_empty() {
        output.push_str("## Notes\n\n");
        for note in &diagram.notes {
            output.push_str(&format!("### {}\n\n{}\n\n", markdown_cell(&note.title), note.text));
        }
    }
    output
}

pub fn export_svg(diagram: &Diagram, grid: bool) -> String {
    const HEADER: f32 = 34.0;
    const ROW: f32 = 24.0;
    let bounds = canvas_bounds(diagram);
    let padding = 40.0;
    let width = (bounds.2 - bounds.0 + padding * 2.0).max(900.0);
    let height = (bounds.3 - bounds.1 + padding * 2.0).max(640.0);
    let offset_x = padding - bounds.0;
    let offset_y = padding - bounds.1;
    let background = if grid { "#f6f8fa" } else { "#ffffff" };
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\"><rect width=\"100%\" height=\"100%\" fill=\"{background}\"/>\n"
    );
    if grid {
        svg.push_str("<defs><pattern id=\"grid\" width=\"24\" height=\"24\" patternUnits=\"userSpaceOnUse\"><path d=\"M 24 0 L 0 0 0 24\" fill=\"none\" stroke=\"#e6eaed\" stroke-width=\"1\"/></pattern></defs><rect width=\"100%\" height=\"100%\" fill=\"url(#grid)\"/>\n");
    }

    for area in &diagram.areas {
        let x = area.x + offset_x;
        let y = area.y + offset_y;
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{}\" fill-opacity=\"0.12\" stroke=\"{}\" stroke-width=\"2\"/><text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"700\">{}</text>\n",
            area.width,
            area.height,
            escape_xml(&area.color),
            escape_xml(&area.color),
            x + 12.0,
            y + 22.0,
            escape_xml(&area.color),
            escape_xml(&area.name)
        ));
    }

    for relation in &diagram.relationships {
        let Some((from_table, from_field)) = resolve_field(
            diagram,
            &relation.from_table,
            &relation.from_field,
        ) else {
            continue;
        };
        let Some((to_table, to_field)) =
            resolve_field(diagram, &relation.to_table, &relation.to_field)
        else {
            continue;
        };
        let a = field_point(from_table, from_field, HEADER, ROW, offset_x, offset_y, true);
        let b = field_point(to_table, to_field, HEADER, ROW, offset_x, offset_y, false);
        let middle = (a.0 + b.0) / 2.0;
        svg.push_str(&format!(
            "<path d=\"M {} {} H {} V {} H {}\" fill=\"none\" stroke=\"#667085\" stroke-width=\"2\"/><circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"#667085\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#344054\">{}</text>\n",
            a.0, a.1, middle, b.1, b.0, b.0, b.1, middle + 4.0, (a.1 + b.1) / 2.0 - 4.0, escape_xml(relation.cardinality.label())
        ));
    }

    for table in &diagram.tables {
        let height = HEADER + if table.collapsed { 0.0 } else { ROW * table.fields.len() as f32 };
        let x = table.x + offset_x;
        let y = table.y + offset_y;
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{height}\" rx=\"7\" fill=\"#ffffff\" stroke=\"#c8d1d8\" stroke-width=\"1.5\"/><path d=\"M {} {} h {}\" stroke=\"{}\" stroke-width=\"6\"/><text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"700\">{}</text>\n",
            table.width, x, y + 3.0, table.width, escape_xml(&table.color), x + 12.0, y + 22.0, escape_xml(&table.name)
        ));
        if !table.collapsed {
            for (index, field) in table.fields.iter().enumerate() {
                let row_y = y + HEADER + index as f32 * ROW;
                let key = if field.primary_key { "PK " } else { "" };
                svg.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" fill=\"#263238\" font-family=\"sans-serif\" font-size=\"13\">{}{}</text><text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"#65727c\" font-family=\"sans-serif\" font-size=\"11\">{}</text>\n",
                    x + 10.0, row_y + 17.0, key, escape_xml(&field.name), x + table.width - 10.0, row_y + 17.0, escape_xml(&field.data_type)
                ));
            }
        }
    }

    for note in &diagram.notes {
        let x = note.x + offset_x;
        let y = note.y + offset_y;
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"{}\" stroke=\"#d7c36e\"/><text x=\"{}\" y=\"{}\" fill=\"#332c14\" font-family=\"sans-serif\" font-size=\"14\" font-weight=\"700\">{}</text><text x=\"{}\" y=\"{}\" fill=\"#332c14\" font-family=\"sans-serif\" font-size=\"12\">{}</text>\n",
            note.width, note.height, escape_xml(&note.color), x + 10.0, y + 20.0, escape_xml(&note.title), x + 10.0, y + 43.0, escape_xml(&note.text).replace('\n', "&#10;")
        ));
    }

    for view in &diagram.views {
        let x = view.x + offset_x;
        let y = view.y + offset_y;
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"64\" rx=\"7\" fill=\"#eef2ff\" stroke=\"#818cf8\"/><text x=\"{}\" y=\"{}\" fill=\"#3730a3\" font-family=\"sans-serif\" font-size=\"14\" font-weight=\"700\">VIEW · {}</text><text x=\"{}\" y=\"{}\" fill=\"#475569\" font-family=\"sans-serif\" font-size=\"11\">{}</text>\n",
            view.width, x + 9.0, y + 20.0, escape_xml(&view.name), x + 9.0, y + 43.0, escape_xml(&view.query.chars().take(36).collect::<String>())
        ));
    }

    svg.push_str("</svg>\n");
    svg
}

pub fn export_mermaid(diagram: &Diagram) -> String {
    let mut output = String::from("erDiagram\n");
    let mut used_names = HashMap::<String, usize>::new();
    let mut table_ids = HashMap::<String, String>::new();

    for table in &diagram.tables {
        let base = mermaid_identifier(&table.name);
        let count = used_names.entry(base.clone()).or_insert(0);
        *count += 1;
        let identifier = if *count == 1 {
            base
        } else {
            format!("{base}_{}", *count)
        };
        table_ids.insert(table.id.clone(), identifier.clone());
        output.push_str(&format!("  {identifier} {{\n"));
        for field in &table.fields {
            let mut constraints = Vec::new();
            if field.primary_key {
                constraints.push("PK");
            }
            if field.unique && !field.primary_key {
                constraints.push("UK");
            }
            if diagram.relationships.iter().any(|relation| relation.from_field == field.id) {
                constraints.push("FK");
            }
            let data_type = if field.size.trim().is_empty() || field.data_type.contains('(') {
                field.data_type.clone()
            } else {
                format!("{}({})", field.data_type, field.size)
            };
            output.push_str(&format!(
                "    {} {}{}\n",
                mermaid_identifier(&data_type),
                mermaid_identifier(&field.name),
                if constraints.is_empty() {
                    String::new()
                } else {
                    format!(" {}", constraints.join(","))
                }
            ));
        }
        output.push_str("  }\n");
    }

    for relation in &diagram.relationships {
        let (Some(from), Some(to)) = (
            table_ids.get(&relation.from_table),
            table_ids.get(&relation.to_table),
        ) else {
            continue;
        };
        let (left, connector, right) = match relation.cardinality {
            crate::model::Cardinality::OneToOne => (from, "||--||", to),
            crate::model::Cardinality::OneToMany => (from, "||--o{", to),
            crate::model::Cardinality::ManyToOne => (to, "||--o{", from),
        };
        output.push_str(&format!(
            "  {left} {connector} {right} : \"{}\"\n",
            relation.name.replace('"', "\\\"")
        ));
    }
    output
}

fn mermaid_identifier(value: &str) -> String {
    let mut identifier = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect::<String>();
    if identifier.is_empty() {
        identifier.push_str("entity");
    }
    if identifier.chars().next().is_some_and(|character| character.is_ascii_digit()) {
        identifier.insert_str(0, "entity_");
    }
    identifier
}

fn markdown_cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', " ")
}

fn field_label(diagram: &Diagram, table_id: &str, field_id: &str) -> String {
    let table = diagram.tables.iter().find(|table| table.id == table_id);
    let field = table.and_then(|table| table.fields.iter().find(|field| field.id == field_id));
    match (table, field) {
        (Some(table), Some(field)) => format!("{}.{}", table.name, field.name),
        _ => "(missing field)".into(),
    }
}

fn canvas_bounds(diagram: &Diagram) -> (f32, f32, f32, f32) {
    let mut min_x: f32 = 0.0;
    let mut min_y: f32 = 0.0;
    let mut max_x: f32 = 900.0;
    let mut max_y: f32 = 640.0;
    for table in &diagram.tables {
        min_x = min_x.min(table.x);
        min_y = min_y.min(table.y);
        max_x = max_x.max(table.x + table.width);
        max_y = max_y.max(table.y + 34.0 + table.fields.len() as f32 * 24.0);
    }
    for area in &diagram.areas {
        min_x = min_x.min(area.x);
        min_y = min_y.min(area.y);
        max_x = max_x.max(area.x + area.width);
        max_y = max_y.max(area.y + area.height);
    }
    for note in &diagram.notes {
        min_x = min_x.min(note.x);
        min_y = min_y.min(note.y);
        max_x = max_x.max(note.x + note.width);
        max_y = max_y.max(note.y + note.height);
    }
    for view in &diagram.views {
        min_x = min_x.min(view.x);
        min_y = min_y.min(view.y);
        max_x = max_x.max(view.x + view.width);
        max_y = max_y.max(view.y + 70.0);
    }
    (min_x, min_y, max_x, max_y)
}

fn resolve_field<'a>(
    diagram: &'a Diagram,
    table_id: &str,
    field_id: &str,
) -> Option<(&'a Table, &'a crate::model::Field)> {
    let table = diagram.tables.iter().find(|table| table.id == table_id)?;
    let field = table.fields.iter().find(|field| field.id == field_id)?;
    Some((table, field))
}

fn field_point(
    table: &Table,
    field: &crate::model::Field,
    header: f32,
    row: f32,
    offset_x: f32,
    offset_y: f32,
    right: bool,
) -> (f32, f32) {
    let index = table
        .fields
        .iter()
        .position(|candidate| candidate.id == field.id)
        .unwrap_or(0);
    (
        table.x + offset_x + if right { table.width } else { 0.0 },
        table.y + offset_y + header + index as f32 * row + row / 2.0,
    )
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
