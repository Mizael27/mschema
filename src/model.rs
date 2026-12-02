use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Database {
    #[default]
    Generic,
    #[serde(rename = "mysql")]
    MySql,
    #[serde(rename = "mariadb")]
    MariaDb,
    #[serde(rename = "postgresql")]
    PostgreSql,
    #[serde(rename = "sqlite")]
    Sqlite,
    #[serde(rename = "transactsql")]
    SqlServer,
    #[serde(rename = "oraclesql")]
    Oracle,
}

impl Database {
    pub const ALL: [Self; 7] = [
        Self::Generic,
        Self::MySql,
        Self::MariaDb,
        Self::PostgreSql,
        Self::Sqlite,
        Self::SqlServer,
        Self::Oracle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Generic => "Generic SQL",
            Self::MySql => "MySQL",
            Self::MariaDb => "MariaDB",
            Self::PostgreSql => "PostgreSQL",
            Self::Sqlite => "SQLite",
            Self::SqlServer => "SQL Server",
            Self::Oracle => "Oracle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cardinality {
    OneToOne,
    #[default]
    OneToMany,
    ManyToOne,
}

impl Cardinality {
    pub fn label(self) -> &'static str {
        match self {
            Self::OneToOne => "1:1",
            Self::OneToMany => "1:N",
            Self::ManyToOne => "N:1",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Field {
    pub id: String,
    pub name: String,
    pub data_type: String,
    pub size: String,
    pub primary_key: bool,
    pub unique: bool,
    pub not_null: bool,
    pub auto_increment: bool,
    pub default_value: String,
    pub check: String,
    pub comment: String,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "column".into(),
            data_type: "VARCHAR".into(),
            size: "255".into(),
            primary_key: false,
            unique: false,
            not_null: false,
            auto_increment: false,
            default_value: String::new(),
            check: String::new(),
            comment: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Index {
    pub id: String,
    pub name: String,
    pub fields: Vec<String>,
    pub unique: bool,
}

impl Default for Index {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "idx_new".into(),
            fields: Vec::new(),
            unique: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Table {
    pub id: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub color: String,
    pub comment: String,
    pub locked: bool,
    pub collapsed: bool,
    pub fields: Vec<Field>,
    pub indexes: Vec<Index>,
}

impl Default for Table {
    fn default() -> Self {
        let mut key = Field::default();
        key.name = "id".into();
        key.data_type = "INT".into();
        key.size.clear();
        key.primary_key = true;
        key.not_null = true;
        key.auto_increment = true;
        Self {
            id: new_id(),
            name: "new_table".into(),
            x: 120.0,
            y: 120.0,
            width: 250.0,
            color: "#286f86".into(),
            comment: String::new(),
            locked: false,
            collapsed: false,
            fields: vec![key],
            indexes: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Relationship {
    pub id: String,
    pub name: String,
    pub from_table: String,
    pub from_field: String,
    pub to_table: String,
    pub to_field: String,
    pub cardinality: Cardinality,
    pub on_update: String,
    pub on_delete: String,
}

impl Default for Relationship {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "fk_new".into(),
            from_table: String::new(),
            from_field: String::new(),
            to_table: String::new(),
            to_field: String::new(),
            cardinality: Cardinality::OneToMany,
            on_update: "NO ACTION".into(),
            on_delete: "NO ACTION".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: String,
}

impl Default for Note {
    fn default() -> Self {
        Self {
            id: new_id(),
            title: "Note".into(),
            text: "Add your notes here".into(),
            x: 120.0,
            y: 120.0,
            width: 220.0,
            height: 150.0,
            color: "#f6df82".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Area {
    pub id: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: String,
}

impl Default for Area {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "Subject area".into(),
            x: 80.0,
            y: 80.0,
            width: 520.0,
            height: 360.0,
            color: "#78a9c5".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EnumType {
    pub id: String,
    pub name: String,
    pub values: Vec<String>,
    pub comment: String,
}

impl Default for EnumType {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "status".into(),
            values: vec!["active".into(), "inactive".into()],
            comment: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct View {
    pub id: String,
    pub name: String,
    pub query: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub materialized: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            id: new_id(),
            name: "new_view".into(),
            query: "SELECT * FROM table_name".into(),
            x: 160.0,
            y: 160.0,
            width: 250.0,
            materialized: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomType {
    pub name: String,
    pub sql_type: String,
    pub color: String,
}

impl Default for CustomType {
    fn default() -> Self {
        Self {
            name: "Custom".into(),
            sql_type: "VARCHAR(255)".into(),
            color: "#5b8c5a".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Diagram {
    pub format_version: u32,
    pub name: String,
    pub database: Database,
    pub tables: Vec<Table>,
    pub relationships: Vec<Relationship>,
    pub notes: Vec<Note>,
    pub areas: Vec<Area>,
    pub enums: Vec<EnumType>,
    pub views: Vec<View>,
    pub custom_types: Vec<CustomType>,
    pub sql_header: String,
}

impl Default for Diagram {
    fn default() -> Self {
        Self {
            format_version: 1,
            name: "Untitled diagram".into(),
            database: Database::PostgreSql,
            tables: Vec::new(),
            relationships: Vec::new(),
            notes: Vec::new(),
            areas: Vec::new(),
            enums: Vec::new(),
            views: Vec::new(),
            custom_types: Vec::new(),
            sql_header: String::new(),
        }
    }
}

impl Diagram {
    pub fn normalize(&mut self) {
        let fields_by_table: std::collections::HashMap<_, std::collections::HashSet<_>> = self
            .tables
            .iter()
            .map(|table| {
                (
                    table.id.clone(),
                    table.fields.iter().map(|field| field.id.clone()).collect(),
                )
            })
            .collect();
        self.relationships.retain(|relation| {
            fields_by_table
                .get(&relation.from_table)
                .is_some_and(|fields| fields.contains(&relation.from_field))
                && fields_by_table
                    .get(&relation.to_table)
                    .is_some_and(|fields| fields.contains(&relation.to_field))
        });
        self.format_version = 1;
    }

    pub fn from_json(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        if value.get("schema_designer").and_then(serde_json::Value::as_bool) == Some(true)
            || value.pointer("/tables/0/fields/0/data_type").is_some()
        {
            let mut diagram: Self = serde_json::from_value(value)?;
            diagram.normalize();
            return Ok(diagram);
        }

        let object = value.as_object();
        let mut diagram = Self::default();
        if let Some(object) = object {
            diagram.name = string_value(object.get("name").or_else(|| object.get("title")))
                .unwrap_or_else(|| diagram.name.clone());
            diagram.database = parse_database(
                string_value(object.get("database")).as_deref().unwrap_or("generic"),
            );
            diagram.sql_header = string_value(object.get("sqlHeader")).unwrap_or_default();

            if let Some(tables) = object.get("tables").and_then(serde_json::Value::as_array) {
                for source in tables {
                    let Some(source) = source.as_object() else {
                        continue;
                    };
                    let mut table = Table {
                        id: string_value(source.get("id")).unwrap_or_else(new_id),
                        name: string_value(source.get("name")).unwrap_or_else(|| "table".into()),
                        x: number_value(source.get("x"), 80.0),
                        y: number_value(source.get("y"), 80.0),
                        width: number_value(source.get("width"), 250.0),
                        color: string_value(source.get("color")).unwrap_or_else(|| "#286f86".into()),
                        comment: string_value(source.get("comment")).unwrap_or_default(),
                        locked: bool_value(source.get("locked"), false),
                        collapsed: bool_value(source.get("collapsed"), false),
                        fields: Vec::new(),
                        indexes: Vec::new(),
                    };
                    if let Some(fields) = source.get("fields").and_then(serde_json::Value::as_array) {
                        for item in fields {
                            let Some(item) = item.as_object() else {
                                continue;
                            };
                            table.fields.push(Field {
                                id: string_value(item.get("id")).unwrap_or_else(new_id),
                                name: string_value(item.get("name")).unwrap_or_else(|| "column".into()),
                                data_type: string_value(item.get("data_type").or_else(|| item.get("type")))
                                    .unwrap_or_else(|| "VARCHAR".into()),
                                size: string_value(item.get("size")).unwrap_or_default(),
                                primary_key: bool_value(item.get("primary_key").or_else(|| item.get("primary")), false),
                                unique: bool_value(item.get("unique"), false),
                                not_null: bool_value(item.get("not_null").or_else(|| item.get("notNull")), false),
                                auto_increment: bool_value(item.get("auto_increment").or_else(|| item.get("increment")), false),
                                default_value: display_value(item.get("default_value").or_else(|| item.get("default"))),
                                check: string_value(item.get("check")).unwrap_or_default(),
                                comment: string_value(item.get("comment")).unwrap_or_default(),
                            });
                        }
                    }
                    if let Some(indexes) = source.get("indexes").or_else(|| source.get("indices")).and_then(serde_json::Value::as_array) {
                        for item in indexes {
                            let Some(item) = item.as_object() else {
                                continue;
                            };
                            let field_names = item
                                .get("fields")
                                .and_then(serde_json::Value::as_array)
                                .map(|fields| {
                                    fields
                                        .iter()
                                        .filter_map(|field| {
                                            let id = string_value(Some(field))?;
                                            table
                                                .fields
                                                .iter()
                                                .find(|candidate| candidate.id == id)
                                                .map(|candidate| candidate.name.clone())
                                                .or(Some(id))
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            table.indexes.push(Index {
                                id: string_value(item.get("id")).unwrap_or_else(new_id),
                                name: string_value(item.get("name")).unwrap_or_else(|| "idx_new".into()),
                                fields: field_names,
                                unique: bool_value(item.get("unique"), false),
                            });
                        }
                    }
                    diagram.tables.push(table);
                }
            }

            if let Some(relations) = object.get("relationships").or_else(|| object.get("references")).and_then(serde_json::Value::as_array) {
                for item in relations {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    let from_table = string_value(item.get("from_table").or_else(|| item.get("startTableId")));
                    let from_field = string_value(item.get("from_field").or_else(|| item.get("startFieldId")));
                    let to_table = string_value(item.get("to_table").or_else(|| item.get("endTableId")));
                    let to_field = string_value(item.get("to_field").or_else(|| item.get("endFieldId")));
                    let (Some(from_table), Some(from_field), Some(to_table), Some(to_field)) =
                        (from_table, from_field, to_table, to_field)
                    else {
                        continue;
                    };
                    let cardinality = match string_value(item.get("cardinality")).unwrap_or_default().to_ascii_lowercase().as_str() {
                        "one_to_one" | "-" => Cardinality::OneToOne,
                        "one_to_many" | "<" => Cardinality::OneToMany,
                        "many_to_one" | ">" => Cardinality::ManyToOne,
                        _ => Cardinality::ManyToOne,
                    };
                    diagram.relationships.push(Relationship {
                        id: string_value(item.get("id")).unwrap_or_else(new_id),
                        name: string_value(item.get("name")).unwrap_or_else(|| "fk_new".into()),
                        from_table,
                        from_field,
                        to_table,
                        to_field,
                        cardinality,
                        on_update: string_value(item.get("on_update").or_else(|| item.get("updateConstraint")))
                            .unwrap_or_else(|| "NO ACTION".into()),
                        on_delete: string_value(item.get("on_delete").or_else(|| item.get("deleteConstraint")))
                            .unwrap_or_else(|| "NO ACTION".into()),
                    });
                }
            }

            if let Some(notes) = object.get("notes").and_then(serde_json::Value::as_array) {
                for item in notes {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    diagram.notes.push(Note {
                        id: string_value(item.get("id")).unwrap_or_else(new_id),
                        title: string_value(item.get("title")).unwrap_or_else(|| "Note".into()),
                        text: string_value(item.get("text").or_else(|| item.get("content"))).unwrap_or_default(),
                        x: number_value(item.get("x"), 100.0),
                        y: number_value(item.get("y"), 100.0),
                        width: number_value(item.get("width"), 220.0),
                        height: number_value(item.get("height"), 150.0),
                        color: string_value(item.get("color")).unwrap_or_else(|| "#f6df82".into()),
                    });
                }
            }

            if let Some(areas) = object.get("areas").or_else(|| object.get("subjectAreas")).and_then(serde_json::Value::as_array) {
                for item in areas {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    diagram.areas.push(Area {
                        id: string_value(item.get("id")).unwrap_or_else(new_id),
                        name: string_value(item.get("name")).unwrap_or_else(|| "Subject area".into()),
                        x: number_value(item.get("x"), 80.0),
                        y: number_value(item.get("y"), 80.0),
                        width: number_value(item.get("width"), 500.0),
                        height: number_value(item.get("height"), 320.0),
                        color: string_value(item.get("color")).unwrap_or_else(|| "#78a9c5".into()),
                    });
                }
            }

            if let Some(enums) = object.get("enums").and_then(serde_json::Value::as_array) {
                for item in enums {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    diagram.enums.push(EnumType {
                        id: string_value(item.get("id")).unwrap_or_else(new_id),
                        name: string_value(item.get("name")).unwrap_or_else(|| "enum_type".into()),
                        values: item
                            .get("values")
                            .and_then(serde_json::Value::as_array)
                            .map(|values| values.iter().filter_map(|value| string_value(Some(value))).collect())
                            .unwrap_or_default(),
                        comment: string_value(item.get("comment")).unwrap_or_default(),
                    });
                }
            }

            if let Some(views) = object.get("views").and_then(serde_json::Value::as_array) {
                for item in views {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    let base = string_value(item.get("baseTableId"))
                        .and_then(|id| diagram.tables.iter().find(|table| table.id == id).map(|table| table.name.clone()));
                    let query = string_value(item.get("query")).unwrap_or_else(|| {
                        format!("SELECT * FROM {}", base.unwrap_or_else(|| "table_name".into()))
                    });
                    diagram.views.push(View {
                        id: string_value(item.get("id")).unwrap_or_else(new_id),
                        name: string_value(item.get("name")).unwrap_or_else(|| "view".into()),
                        query,
                        x: number_value(item.get("x"), 100.0),
                        y: number_value(item.get("y"), 100.0),
                        width: number_value(item.get("width"), 260.0),
                        materialized: bool_value(item.get("materialized"), false),
                    });
                }
            }

            if let Some(types) = object.get("custom_types").or_else(|| object.get("types")).and_then(serde_json::Value::as_array) {
                for item in types {
                    let Some(item) = item.as_object() else {
                        continue;
                    };
                    diagram.custom_types.push(CustomType {
                        name: string_value(item.get("name")).unwrap_or_else(|| "Custom".into()),
                        sql_type: string_value(item.get("sql_type").or_else(|| item.get("type")))
                            .unwrap_or_else(|| "VARCHAR(255)".into()),
                        color: string_value(item.get("color")).unwrap_or_else(|| "#5b8c5a".into()),
                    });
                }
            }
        }
        diagram.normalize();
        Ok(diagram)
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "format_version": self.format_version,
            "title": self.name,
            "database": database_slug(self.database),
            "sqlHeader": self.sql_header,
            "tables": self.tables.iter().map(|table| {
                serde_json::json!({
                    "id": table.id,
                    "name": table.name,
                    "x": table.x,
                    "y": table.y,
                    "width": table.width,
                    "color": table.color,
                    "comment": table.comment,
                    "locked": table.locked,
                    "collapsed": table.collapsed,
                    "fields": table.fields.iter().map(|field| serde_json::json!({
                        "id": field.id,
                        "name": field.name,
                        "type": field.data_type,
                        "size": field.size,
                        "primary": field.primary_key,
                        "unique": field.unique,
                        "notNull": field.not_null,
                        "increment": field.auto_increment,
                        "default": field.default_value,
                        "check": field.check,
                        "comment": field.comment,
                    })).collect::<Vec<_>>(),
                    "indices": table.indexes.iter().map(|index| serde_json::json!({
                        "id": index.id,
                        "name": index.name,
                        "fields": index.fields.iter().map(|name| table.fields.iter().find(|field| &field.name == name).map(|field| field.id.clone()).unwrap_or_else(|| name.clone())).collect::<Vec<_>>(),
                        "unique": index.unique,
                    })).collect::<Vec<_>>(),
                })
            }).collect::<Vec<_>>(),
            "relationships": self.relationships.iter().map(|relation| serde_json::json!({
                "id": relation.id,
                "name": relation.name,
                "startTableId": relation.from_table,
                "from_table": relation.from_table,
                "startFieldId": relation.from_field,
                "from_field": relation.from_field,
                "endTableId": relation.to_table,
                "to_table": relation.to_table,
                "endFieldId": relation.to_field,
                "to_field": relation.to_field,
                "cardinality": cardinality_slug(relation.cardinality),
                "updateConstraint": relation.on_update,
                "deleteConstraint": relation.on_delete,
            })).collect::<Vec<_>>(),
            "notes": self.notes.iter().enumerate().map(|(index, note)| serde_json::json!({
                "id": index,
                "title": note.title,
                "content": note.text,
                "text": note.text,
                "x": note.x,
                "y": note.y,
                "width": note.width,
                "height": note.height,
                "color": note.color,
            })).collect::<Vec<_>>(),
            "subjectAreas": self.areas,
            "areas": self.areas,
            "enums": self.enums,
            "views": self.views.iter().map(|view| serde_json::json!({
                "id": view.id,
                "name": view.name,
                "query": view.query,
                "x": view.x,
                "y": view.y,
                "width": view.width,
                "materialized": view.materialized,
                "joins": [],
                "columns": [],
                "conditions": [],
                "color": "#718096",
            })).collect::<Vec<_>>(),
            "types": self.custom_types.iter().map(|item| serde_json::json!({
                "name": item.name,
                "type": item.sql_type,
                "sql_type": item.sql_type,
                "color": item.color,
                "fields": [],
                "comment": "",
            })).collect::<Vec<_>>(),
            "custom_types": self.custom_types,
        })
    }
}

fn string_value(value: Option<&serde_json::Value>) -> Option<String> {
    value.and_then(|value| match value {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        _ => None,
    })
}

fn display_value(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(|value| match value {
            serde_json::Value::String(value) => Some(value.clone()),
            serde_json::Value::Number(value) => Some(value.to_string()),
            serde_json::Value::Bool(value) => Some(value.to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

fn number_value(value: Option<&serde_json::Value>, fallback: f32) -> f32 {
    value
        .and_then(serde_json::Value::as_f64)
        .map(|value| value as f32)
        .unwrap_or(fallback)
}

fn bool_value(value: Option<&serde_json::Value>, fallback: bool) -> bool {
    value.and_then(serde_json::Value::as_bool).unwrap_or(fallback)
}

fn parse_database(value: &str) -> Database {
    match value.to_ascii_lowercase().as_str() {
        "mysql" => Database::MySql,
        "mariadb" => Database::MariaDb,
        "postgres" | "postgresql" => Database::PostgreSql,
        "sqlite" => Database::Sqlite,
        "transactsql" | "sqlserver" | "mssql" => Database::SqlServer,
        "oracle" | "oraclesql" => Database::Oracle,
        _ => Database::Generic,
    }
}

fn database_slug(database: Database) -> &'static str {
    match database {
        Database::Generic => "generic",
        Database::MySql => "mysql",
        Database::MariaDb => "mariadb",
        Database::PostgreSql => "postgresql",
        Database::Sqlite => "sqlite",
        Database::SqlServer => "transactsql",
        Database::Oracle => "oraclesql",
    }
}

fn cardinality_slug(cardinality: Cardinality) -> &'static str {
    match cardinality {
        Cardinality::OneToOne => "one_to_one",
        Cardinality::OneToMany => "one_to_many",
        Cardinality::ManyToOne => "many_to_one",
    }
}
