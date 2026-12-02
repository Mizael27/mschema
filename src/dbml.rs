use crate::model::{
    new_id, Cardinality, Database, Diagram, EnumType, Field, Index, Relationship, Table,
};

pub struct DbmlReport {
    pub diagram: Diagram,
    pub warnings: Vec<String>,
}

pub fn export_dbml(diagram: &Diagram) -> String {
    let mut output = format!(
        "Project {} {{\n  database_type: '{}'\n}}\n\n",
        quote_dbml(&diagram.name),
        database_name(diagram.database)
    );

    for enum_type in &diagram.enums {
        output.push_str(&format!("Enum {} {{\n", quote_dbml(&enum_type.name)));
        for value in &enum_type.values {
            output.push_str(&format!("  {}\n", quote_dbml(value)));
        }
        output.push_str("}\n\n");
    }

    for table in &diagram.tables {
        output.push_str(&format!("Table {} {{\n", quote_dbml(&table.name)));
        for field in &table.fields {
            let mut options = Vec::new();
            if field.primary_key {
                options.push("pk".to_owned());
            }
            if field.auto_increment {
                options.push("increment".to_owned());
            }
            if field.not_null {
                options.push("not null".to_owned());
            }
            if field.unique {
                options.push("unique".to_owned());
            }
            if !field.default_value.trim().is_empty() {
                options.push(format!("default: {}", field.default_value.trim()));
            }
            if !field.comment.trim().is_empty() {
                options.push(format!("note: '{}'", escape_single(&field.comment)));
            }
            let type_name = if field.data_type.contains('(') || field.size.is_empty() {
                field.data_type.clone()
            } else {
                format!("{}({})", field.data_type, field.size)
            };
            output.push_str(&format!(
                "  {} {}{}\n",
                quote_dbml(&field.name),
                quote_dbml(&type_name),
                if options.is_empty() {
                    String::new()
                } else {
                    format!(" [ {} ]", options.join(", "))
                }
            ));
        }
        if !table.comment.trim().is_empty() {
            output.push_str(&format!(
                "\n  Note: '{}'\n",
                escape_single(&table.comment)
            ));
        }
        if !table.indexes.is_empty() {
            output.push_str("\n  Indexes {\n");
            for index in &table.indexes {
                if index.fields.is_empty() {
                    continue;
                }
                let columns = index
                    .fields
                    .iter()
                    .map(|field| quote_dbml(field))
                    .collect::<Vec<_>>()
                    .join(", ");
                let unique = if index.unique { ", unique" } else { "" };
                output.push_str(&format!(
                    "    ({columns}) [name: '{}'{}]\n",
                    escape_single(&index.name), unique
                ));
            }
            output.push_str("  }\n");
        }
        output.push_str("}\n\n");
    }

    for relation in &diagram.relationships {
        let Some((from_table, from_field)) = resolve_reference(
            diagram,
            &relation.from_table,
            &relation.from_field,
        ) else {
            continue;
        };
        let Some((to_table, to_field)) =
            resolve_reference(diagram, &relation.to_table, &relation.to_field)
        else {
            continue;
        };
        let operator = match relation.cardinality {
            Cardinality::OneToOne => "-",
            Cardinality::OneToMany => "<",
            Cardinality::ManyToOne => ">",
        };
        output.push_str(&format!(
            "Ref: {}.{} {} {}.{}\n",
            quote_dbml(&from_table),
            quote_dbml(&from_field),
            operator,
            quote_dbml(&to_table),
            quote_dbml(&to_field)
        ));
    }
    output
}

pub fn import_dbml(source: &str, title: &str) -> DbmlReport {
    let mut diagram = Diagram {
        name: title.to_owned(),
        ..Diagram::default()
    };
    let mut warnings = Vec::new();
    let mut current_table: Option<usize> = None;
    let mut current_enum: Option<usize> = None;
    let mut current_indexes = false;
    let mut references = Vec::new();

    for (line_number, raw_line) in source.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line == "}" {
            if current_indexes {
                current_indexes = false;
            } else {
                current_table = None;
                current_enum = None;
            }
            continue;
        }

        let lower = line.to_ascii_lowercase();
        if lower.starts_with("project ") {
            if let Some((_, value)) = line.split_once("database_type:") {
                diagram.database = parse_database(value.trim().trim_matches('\'').trim_matches('"'));
            }
            continue;
        }
        if lower.starts_with("table ") && line.ends_with('{') {
            let name = parse_block_name(&line[6..]);
            let mut table = Table::default();
            if let Some(name) = name {
                table.name = name;
                table.fields.clear();
                diagram.tables.push(table);
                current_table = Some(diagram.tables.len() - 1);
                current_enum = None;
            } else {
                warnings.push(format!("Invalid table declaration on line {}.", line_number + 1));
            }
            continue;
        }
        if lower.starts_with("enum ") && line.ends_with('{') {
            let name = parse_block_name(&line[5..]);
            if let Some(name) = name {
                diagram.enums.push(EnumType {
                    name,
                    values: Vec::new(),
                    ..EnumType::default()
                });
                current_enum = Some(diagram.enums.len() - 1);
                current_table = None;
            }
            continue;
        }
        if lower.starts_with("ref:") {
            references.push(line[4..].trim().to_owned());
            continue;
        }
        if let Some(index) = current_enum {
            if let Some(value) = parse_identifier(line.split_whitespace().next().unwrap_or("")) {
                diagram.enums[index].values.push(value);
            }
            continue;
        }
        if let Some(table_index) = current_table {
            if lower.starts_with("note:") {
                diagram.tables[table_index].comment = unquote(line[5..].trim());
                continue;
            }
            if lower.starts_with("indexes") && line.ends_with('{') {
                current_indexes = true;
                continue;
            }
            if current_indexes {
                if let Some(parsed_index) = parse_dbml_index(line) {
                    diagram.tables[table_index].indexes.push(parsed_index);
                } else {
                    warnings.push(format!(
                        "Skipped unrecognized index on line {}.",
                        line_number + 1
                    ));
                }
                continue;
            }
            if let Some(field) = parse_dbml_field(line) {
                diagram.tables[table_index].fields.push(field);
            } else {
                warnings.push(format!("Skipped unrecognized table entry on line {}.", line_number + 1));
            }
        }
    }

    for reference in references {
        if let Some(relation) = parse_reference(&diagram, &reference) {
            diagram.relationships.push(relation);
        } else {
            warnings.push(format!("Could not resolve DBML reference: {reference}"));
        }
    }
    for (index, table) in diagram.tables.iter_mut().enumerate() {
        table.x = 80.0 + (index % 3) as f32 * 320.0;
        table.y = 80.0 + (index / 3) as f32 * 260.0;
    }
    DbmlReport { diagram, warnings }
}

fn database_name(database: Database) -> &'static str {
    match database {
        Database::Generic => "generic",
        Database::MySql => "mysql",
        Database::MariaDb => "mariadb",
        Database::PostgreSql => "postgresql",
        Database::Sqlite => "sqlite",
        Database::SqlServer => "sqlserver",
        Database::Oracle => "oracle",
    }
}

fn parse_database(value: &str) -> Database {
    match value.to_ascii_lowercase().as_str() {
        "mysql" => Database::MySql,
        "mariadb" => Database::MariaDb,
        "postgres" | "postgresql" => Database::PostgreSql,
        "sqlite" => Database::Sqlite,
        "sqlserver" | "mssql" => Database::SqlServer,
        "oracle" | "oraclesql" => Database::Oracle,
        _ => Database::Generic,
    }
}

fn quote_dbml(value: &str) -> String {
    format!("`{}`", value.replace('`', "\\`"))
}

fn escape_single(value: &str) -> String {
    value.replace('\'', "\\'")
}

fn parse_block_name(input: &str) -> Option<String> {
    let token = input.trim().trim_end_matches('{').trim();
    parse_identifier(token.split('[').next()?.trim())
}

fn parse_identifier(input: &str) -> Option<String> {
    let token = input.trim().trim_end_matches(',');
    if token.is_empty() {
        return None;
    }
    if token.starts_with('`') && token.ends_with('`') && token.len() > 1 {
        Some(token[1..token.len() - 1].replace("\\`", "`"))
    } else if token.starts_with('"') && token.ends_with('"') && token.len() > 1 {
        Some(token[1..token.len() - 1].replace("\"\"", "\""))
    } else {
        Some(token.to_owned())
    }
}

fn parse_dbml_field(line: &str) -> Option<Field> {
    let line = line.trim().trim_end_matches(',');
    let open = line.find('[').unwrap_or(line.len());
    let (definition, settings) = if open < line.len() {
        (&line[..open], line[open + 1..].trim_end_matches(']'))
    } else {
        (line, "")
    };
    let (name, rest) = split_identifier_type(definition)?;
    let (data_type, size) = parse_type(rest.trim());
    let upper = settings.to_ascii_uppercase();
    let mut field = Field {
        name,
        data_type,
        size,
        primary_key: upper.contains("PK"),
        unique: upper.contains("UNIQUE"),
        not_null: upper.contains("NOT NULL"),
        auto_increment: upper.contains("INCREMENT"),
        ..Field::default()
    };
    if let Some(default) = find_setting(settings, "default:") {
        field.default_value = default.trim().to_owned();
    }
    if let Some(note) = find_setting(settings, "note:") {
        field.comment = unquote(note.trim());
    }
    Some(field)
}

fn parse_dbml_index(line: &str) -> Option<Index> {
    let open = line.find('(')?;
    let close = line[open + 1..].find(')')? + open + 1;
    let fields = line[open + 1..close]
        .split(',')
        .filter_map(|field| parse_identifier(field.trim()))
        .collect::<Vec<_>>();
    if fields.is_empty() {
        return None;
    }
    let settings = line[close + 1..]
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']');
    let name = find_setting(settings, "name:")
        .map(unquote)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("idx_{}", fields.join("_")));
    let unique = settings
        .split(',')
        .any(|setting| setting.trim().eq_ignore_ascii_case("unique"));
    Some(Index {
        id: new_id(),
        name,
        fields,
        unique,
    })
}

fn split_identifier_type(input: &str) -> Option<(String, &str)> {
    let input = input.trim_start();
    if input.starts_with('`') || input.starts_with('"') {
        let quote = input.chars().next()?;
        let end = input[1..].find(quote)? + 1;
        let name = parse_identifier(&input[..=end])?;
        return Some((name, input[end + 1..].trim_start()));
    }
    let end = input.find(char::is_whitespace)?;
    Some((input[..end].to_owned(), input[end..].trim_start()))
}

fn parse_type(value: &str) -> (String, String) {
    if let Some(open) = value.find('(') {
        if let Some(close) = value.rfind(')') {
            return (
                value[..open].trim().to_owned(),
                value[open + 1..close].trim().to_owned(),
            );
        }
    }
    (value.to_owned(), String::new())
}

fn find_setting<'a>(input: &'a str, name: &str) -> Option<&'a str> {
    let lower = input.to_ascii_lowercase();
    let index = lower.find(&name.to_ascii_lowercase())? + name.len();
    let rest = input[index..].trim_start();
    let end = rest.find(',').unwrap_or(rest.len());
    Some(rest[..end].trim())
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        value[1..value.len() - 1].replace("\\'", "'")
    } else {
        value.to_owned()
    }
}

fn parse_reference(diagram: &Diagram, value: &str) -> Option<Relationship> {
    let value = value.trim().trim_matches('"');
    let (left, right, cardinality) = if let Some((left, right)) = value.split_once('>') {
        (left, right, Cardinality::ManyToOne)
    } else if let Some((left, right)) = value.split_once('<') {
        (right, left, Cardinality::ManyToOne)
    } else if let Some((left, right)) = value.split_once('-') {
        (left, right, Cardinality::OneToOne)
    } else {
        return None;
    };
    let (from_table, from_field) = left.trim().split_once('.')?;
    let (to_table, to_field) = right.trim().split_once('.')?;
    let (from_table_obj, from_field_obj) = find_field(diagram, from_table, from_field)?;
    let (to_table_obj, to_field_obj) = find_field(diagram, to_table, to_field)?;
    Some(Relationship {
        id: new_id(),
        name: format!("fk_{}_{}", from_table, to_table),
        from_table: from_table_obj.id.clone(),
        from_field: from_field_obj.id.clone(),
        to_table: to_table_obj.id.clone(),
        to_field: to_field_obj.id.clone(),
        cardinality,
        ..Relationship::default()
    })
}

fn find_field<'a>(diagram: &'a Diagram, table_name: &str, field_name: &str) -> Option<(&'a Table, &'a Field)> {
    let table = diagram
        .tables
        .iter()
        .find(|table| table.name.eq_ignore_ascii_case(table_name.trim_matches('`')))?;
    let field = table
        .fields
        .iter()
        .find(|field| field.name.eq_ignore_ascii_case(field_name.trim_matches('`')))?;
    Some((table, field))
}

fn resolve_reference<'a>(
    diagram: &'a Diagram,
    table_id: &str,
    field_id: &str,
) -> Option<(String, String)> {
    let table = diagram.tables.iter().find(|table| table.id == table_id)?;
    let field = table.fields.iter().find(|field| field.id == field_id)?;
    Some((table.name.clone(), field.name.clone()))
}
