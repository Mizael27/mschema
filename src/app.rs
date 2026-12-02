use crate::dbml::{export_dbml, import_dbml};
use crate::export::{export_markdown, export_mermaid, export_svg};
use crate::model::{
    new_id, Area, Cardinality, CustomType, Database, Diagram, EnumType, Field, Index, Note,
    Relationship, Table, View,
};
use crate::sql::{export_sql, import_sql};
use directories::ProjectDirs;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const TABLE_HEADER: f32 = 34.0;
const FIELD_ROW: f32 = 25.0;
const HISTORY_LIMIT: usize = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Selection {
    None,
    Table(String),
    Field(String, String),
    Relationship(String),
    Note(String),
    Area(String),
    Enum(String),
    View(String),
    CustomType(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tool {
    #[default]
    Select,
    Pan,
    Relationship,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SideTab {
    #[default]
    Tables,
    Relationships,
    Notes,
    Areas,
    Enums,
    Views,
    Types,
}

pub struct SchemaApp {
    diagram: Diagram,
    project_path: Option<PathBuf>,
    selection: Selection,
    tool: Tool,
    side_tab: SideTab,
    zoom: f32,
    canvas_pan: Vec2,
    show_grid: bool,
    snap_grid: bool,
    dark_mode: bool,
    show_sql_window: bool,
    show_sql_import: bool,
    sql_import_text: String,
    sql_preview: String,
    status: String,
    dirty: bool,
    last_autosave: Instant,
    undo_stack: Vec<Diagram>,
    redo_stack: Vec<Diagram>,
    drag_selection: Option<Selection>,
    dragging_pan: bool,
    pending_relation_table: Option<String>,
    relation_cardinality: Cardinality,
}

impl SchemaApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        let mut diagram = Diagram::default();
        let mut status = "Ready · all data stays on this device".to_owned();
        if let Some(path) = autosave_path() {
            if let Ok(bytes) = fs::read(path) {
                if let Ok(value) = serde_json::from_slice(&bytes) {
                    if let Ok(recovered) = Diagram::from_json(value) {
                        diagram = recovered;
                        status = "Recovered the last local draft".into();
                    }
                }
            }
        }
        Self {
            diagram,
            project_path: None,
            selection: Selection::None,
            tool: Tool::Select,
            side_tab: SideTab::Tables,
            zoom: 1.0,
            canvas_pan: Vec2::ZERO,
            show_grid: true,
            snap_grid: false,
            dark_mode: false,
            show_sql_window: false,
            show_sql_import: false,
            sql_import_text: String::new(),
            sql_preview: String::new(),
            status,
            dirty: false,
            last_autosave: Instant::now(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            drag_selection: None,
            dragging_pan: false,
            pending_relation_table: None,
            relation_cardinality: Cardinality::ManyToOne,
        }
    }

    fn update_shortcuts(&mut self, ctx: &egui::Context) {
        let keys = ctx.input(|input| {
            let command = input.modifiers.command;
            (
                command && input.key_pressed(egui::Key::N),
                command && input.key_pressed(egui::Key::S),
                command && input.modifiers.shift && input.key_pressed(egui::Key::S),
                command && input.key_pressed(egui::Key::O),
                command && input.key_pressed(egui::Key::Z),
                command && input.key_pressed(egui::Key::Y),
                input.key_pressed(egui::Key::Delete),
            )
        });
        if keys.0 {
            self.new_project();
        } else if keys.1 {
            self.save_project(false);
        } else if keys.2 {
            self.save_project(true);
        } else if keys.3 {
            self.open_project();
        }
        if keys.4 {
            self.undo();
        }
        if keys.5 {
            self.redo();
        }
        if keys.6 {
            self.delete_selection();
        }
    }

    fn top_menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("main_menu")
            .exact_height(38.0)
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("New diagram     Ctrl+N").clicked() {
                            self.new_project();
                            ui.close_menu();
                        }
                        if ui.button("Open diagram…     Ctrl+O").clicked() {
                            self.open_project();
                            ui.close_menu();
                        }
                        if ui.button("Import SQL file…").clicked() {
                            self.import_sql_file();
                            ui.close_menu();
                        }
                        if ui.button("Paste SQL…").clicked() {
                            self.show_sql_import = true;
                            ui.close_menu();
                        }
                        if ui.button("Import DBML file…").clicked() {
                            self.import_dbml_file();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Save     Ctrl+S").clicked() {
                            self.save_project(false);
                            ui.close_menu();
                        }
                        if ui.button("Save as…     Ctrl+Shift+S").clicked() {
                            self.save_project(true);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Export SQL…").clicked() {
                            self.export_to_file("sql");
                            ui.close_menu();
                        }
                        if ui.button("Export DBML…").clicked() {
                            self.export_to_file("dbml");
                            ui.close_menu();
                        }
                        if ui.button("Export SVG…").clicked() {
                            self.export_to_file("svg");
                            ui.close_menu();
                        }
                        if ui.button("Export Mermaid…").clicked() {
                            self.export_to_file("mermaid");
                            ui.close_menu();
                        }
                        if ui.button("Export documentation…").clicked() {
                            self.export_to_file("md");
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Edit", |ui| {
                        if ui.add_enabled(!self.undo_stack.is_empty(), egui::Button::new("Undo     Ctrl+Z")).clicked() {
                            self.undo();
                            ui.close_menu();
                        }
                        if ui.add_enabled(!self.redo_stack.is_empty(), egui::Button::new("Redo     Ctrl+Y")).clicked() {
                            self.redo();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Delete selected     Del").clicked() {
                            self.delete_selection();
                            ui.close_menu();
                        }
                        if ui.button("Duplicate selected").clicked() {
                            self.duplicate_selection();
                            ui.close_menu();
                        }
                        if ui.button("Auto arrange tables").clicked() {
                            self.auto_layout();
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("View", |ui| {
                        ui.checkbox(&mut self.show_grid, "Show grid");
                        ui.checkbox(&mut self.snap_grid, "Snap to grid");
                        if ui.checkbox(&mut self.dark_mode, "Dark theme").changed() {
                            ctx.set_visuals(if self.dark_mode {
                                egui::Visuals::dark()
                            } else {
                                egui::Visuals::light()
                            });
                        }
                        if ui.button("Fit diagram to canvas").clicked() {
                            self.fit_canvas();
                            ui.close_menu();
                        }
                        if ui.button("Generated SQL").clicked() {
                            self.sql_preview = export_sql(&self.diagram);
                            self.show_sql_window = true;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Help", |ui| {
                        ui.label("Schema Designer · native Rust edition");
                        ui.label("Offline ER diagrams, SQL and DBML");
                        ui.label("The drawDB project is used only as a reference.");
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(if self.dirty { "● Unsaved changes" } else { "Saved locally" });
                        ui.separator();
                        egui::ComboBox::from_id_salt("database_target")
                            .selected_text(self.diagram.database.label())
                            .show_ui(ui, |ui| {
                                for db in Database::ALL {
                                    let previous = self.diagram.database;
                                    if ui
                                        .selectable_value(&mut self.diagram.database, db, db.label())
                                        .changed()
                                    {
                                        let selected = self.diagram.database;
                                        self.diagram.database = previous;
                                        self.record_undo();
                                        self.diagram.database = selected;
                                        self.status = format!("SQL target: {}", db.label());
                                    }
                                }
                            });
                    });
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("objects_panel")
            .resizable(true)
            .default_width(255.0)
            .min_width(210.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.heading("Diagram");
                ui.label(egui::RichText::new(&self.diagram.name).weak().small());
                ui.add_space(8.0);
                egui::Grid::new("tool_grid")
                    .num_columns(2)
                    .spacing([5.0, 5.0])
                    .show(ui, |ui| {
                        if ui.selectable_label(self.tool == Tool::Select, "↖ Select").clicked() {
                            self.tool = Tool::Select;
                            self.pending_relation_table = None;
                        }
                        if ui.selectable_label(self.tool == Tool::Pan, "✋ Pan").clicked() {
                            self.tool = Tool::Pan;
                        }
                        ui.end_row();
                        if ui.selectable_label(self.tool == Tool::Relationship, "↗ Relation").clicked() {
                            self.tool = Tool::Relationship;
                            self.pending_relation_table = None;
                            self.status = "Select the foreign-key table, then the referenced table".into();
                        }
                        if ui.button("＋ Table").clicked() {
                            self.add_table();
                        }
                        ui.end_row();
                    });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in [
                        (SideTab::Tables, "Tables"),
                        (SideTab::Relationships, "Links"),
                        (SideTab::Notes, "Notes"),
                        (SideTab::Areas, "Areas"),
                        (SideTab::Enums, "Enums"),
                        (SideTab::Views, "Views"),
                        (SideTab::Types, "Types"),
                    ] {
                        if ui.selectable_label(self.side_tab == tab, label).clicked() {
                            self.side_tab = tab;
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| self.draw_object_list(ui));
            });
    }

    fn draw_object_list(&mut self, ui: &mut egui::Ui) {
        match self.side_tab {
            SideTab::Tables => {
                if ui.button("＋ Add table").clicked() {
                    self.add_table();
                }
                let items: Vec<_> = self
                    .diagram
                    .tables
                    .iter()
                    .map(|table| (table.id.clone(), table.name.clone(), table.fields.len()))
                    .collect();
                if items.is_empty() {
                    ui.label("Add a table to start the diagram.");
                }
                for (id, name, columns) in items {
                    if ui
                        .selectable_label(
                            matches!(self.selection, Selection::Table(ref selected) if selected == &id)
                                || matches!(self.selection, Selection::Field(ref table, _) if table == &id),
                            format!("▦  {name}  ·  {columns}"),
                        )
                        .clicked()
                    {
                        self.selection = Selection::Table(id);
                    }
                }
            }
            SideTab::Relationships => {
                if ui.button("＋ Create relation").clicked() {
                    self.tool = Tool::Relationship;
                    self.pending_relation_table = None;
                    self.status = "Choose the foreign-key table, then the referenced table".into();
                }
                let items: Vec<_> = self
                    .diagram
                    .relationships
                    .iter()
                    .map(|relation| (relation.id.clone(), relation.name.clone()))
                    .collect();
                if items.is_empty() {
                    ui.label("Relationships connect fields between tables.");
                }
                for (id, name) in items {
                    if ui.selectable_label(self.selection == Selection::Relationship(id.clone()), format!("↗  {name}")).clicked() {
                        self.selection = Selection::Relationship(id);
                    }
                }
            }
            SideTab::Notes => {
                if ui.button("＋ Add note").clicked() {
                    self.add_note();
                }
                let items: Vec<_> = self.diagram.notes.iter().map(|note| (note.id.clone(), note.title.clone())).collect();
                for (id, name) in items {
                    if ui.selectable_label(self.selection == Selection::Note(id.clone()), format!("▤  {name}")).clicked() {
                        self.selection = Selection::Note(id);
                    }
                }
            }
            SideTab::Areas => {
                if ui.button("＋ Add subject area").clicked() {
                    self.add_area();
                }
                let items: Vec<_> = self.diagram.areas.iter().map(|area| (area.id.clone(), area.name.clone())).collect();
                for (id, name) in items {
                    if ui.selectable_label(self.selection == Selection::Area(id.clone()), format!("▱  {name}")).clicked() {
                        self.selection = Selection::Area(id);
                    }
                }
            }
            SideTab::Enums => {
                if ui.button("＋ Add enum").clicked() {
                    self.add_enum();
                }
                let items: Vec<_> = self.diagram.enums.iter().map(|item| (item.id.clone(), item.name.clone())).collect();
                for (id, name) in items {
                    if ui.selectable_label(self.selection == Selection::Enum(id.clone()), format!("◉  {name}")).clicked() {
                        self.selection = Selection::Enum(id);
                    }
                }
            }
            SideTab::Views => {
                if ui.button("＋ Add view").clicked() {
                    self.add_view();
                }
                let items: Vec<_> = self.diagram.views.iter().map(|view| (view.id.clone(), view.name.clone())).collect();
                for (id, name) in items {
                    if ui.selectable_label(self.selection == Selection::View(id.clone()), format!("◫  {name}")).clicked() {
                        self.selection = Selection::View(id);
                    }
                }
            }
            SideTab::Types => {
                if ui.button("＋ Add custom type").clicked() {
                    self.add_custom_type();
                }
                for (index, item) in self.diagram.custom_types.iter().enumerate() {
                    if ui.selectable_label(self.selection == Selection::CustomType(index), format!("◇  {}", item.name)).clicked() {
                        self.selection = Selection::CustomType(index);
                    }
                }
            }
        }
    }

    fn inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector_panel")
            .resizable(true)
            .default_width(310.0)
            .min_width(270.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.heading("Properties");
                    if !matches!(self.selection, Selection::None) && ui.button("Delete").clicked() {
                        self.delete_selection();
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| self.draw_inspector(ui));
            });
    }

    fn draw_inspector(&mut self, ui: &mut egui::Ui) {
        let selection = self.selection.clone();
        match selection {
            Selection::None => {
                ui.label("Select an object on the canvas or in the list.");
                ui.add_space(8.0);
                ui.label("Canvas shortcuts");
                ui.label("Ctrl+S  Save diagram");
                ui.label("Ctrl+Z / Ctrl+Y  Undo / redo");
                ui.label("Ctrl+mouse wheel  Zoom");
                ui.label("Drag empty canvas  Pan");
            }
            Selection::Table(id) => self.edit_table(ui, &id, None),
            Selection::Field(table_id, field_id) => self.edit_table(ui, &table_id, Some(&field_id)),
            Selection::Relationship(id) => self.edit_relationship(ui, &id),
            Selection::Note(id) => self.edit_note(ui, &id),
            Selection::Area(id) => self.edit_area(ui, &id),
            Selection::Enum(id) => self.edit_enum(ui, &id),
            Selection::View(id) => self.edit_view(ui, &id),
            Selection::CustomType(index) => self.edit_custom_type(ui, index),
        }
    }

    fn edit_table(&mut self, ui: &mut egui::Ui, table_id: &str, selected_field: Option<&str>) {
        let before = self.diagram.clone();
        let mut changed = false;
        let mut next_selection = None;
        let mut removed_field = None;
        let Some(table) = self.diagram.tables.iter_mut().find(|table| table.id == table_id) else {
            self.selection = Selection::None;
            return;
        };

        ui.label("TABLE");
        changed |= edit_text(ui, "Name", &mut table.name);
        changed |= edit_text(ui, "Color", &mut table.color);
        changed |= edit_text(ui, "Comment", &mut table.comment);
        changed |= ui.checkbox(&mut table.locked, "Lock position").changed();
        changed |= ui.checkbox(&mut table.collapsed, "Collapse fields").changed();
        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("Columns");
            if ui.small_button("＋ Add").clicked() {
                let mut field = Field::default();
                field.name = format!("column_{}", table.fields.len() + 1);
                table.fields.push(field);
                changed = true;
            }
        });

        let can_remove_field = table.fields.len() > 1;
        for index in 0..table.fields.len() {
            ui.push_id(table.fields[index].id.clone(), |ui| {
                ui.horizontal(|ui| {
                    let field = &mut table.fields[index];
                    if ui
                        .selectable_label(
                            selected_field == Some(field.id.as_str()),
                            if field.primary_key {
                                format!("🔑 {}", field.name)
                            } else {
                                field.name.clone()
                            },
                        )
                        .clicked()
                    {
                        next_selection = Some(field.id.clone());
                    }
                    if ui.small_button("×").clicked() && can_remove_field {
                        removed_field = Some(field.id.clone());
                    }
                });
            });
        }

        if let Some(field_id) = selected_field {
            ui.separator();
            if let Some(field) = table.fields.iter_mut().find(|field| field.id == field_id) {
                ui.strong("Column details");
                changed |= edit_text(ui, "Name", &mut field.name);
                changed |= edit_text(ui, "Type", &mut field.data_type);
                changed |= edit_text(ui, "Size", &mut field.size);
                changed |= ui.checkbox(&mut field.primary_key, "Primary key").changed();
                changed |= ui.checkbox(&mut field.not_null, "Not null").changed();
                changed |= ui.checkbox(&mut field.unique, "Unique").changed();
                changed |= ui
                    .checkbox(&mut field.auto_increment, "Auto increment")
                    .changed();
                changed |= edit_text(ui, "Default", &mut field.default_value);
                changed |= edit_text(ui, "Check", &mut field.check);
                changed |= edit_text(ui, "Comment", &mut field.comment);
            }
        }

        ui.separator();
        ui.horizontal(|ui| {
            ui.strong("Indexes");
            if ui.small_button("＋ Add").clicked() {
                let mut index = Index::default();
                index.name = format!("idx_{}", table.name);
                if let Some(field) = table.fields.first() {
                    index.fields.push(field.name.clone());
                }
                table.indexes.push(index);
                changed = true;
            }
        });
        for index in &mut table.indexes {
            changed |= edit_text(ui, "Index", &mut index.name);
            let mut field_names = index.fields.join(", ");
            if edit_text(ui, "Fields", &mut field_names) {
                index.fields = field_names
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect();
                changed = true;
            }
            changed |= ui.checkbox(&mut index.unique, "Unique index").changed();
        }

        if let Some(field_id) = removed_field {
            table.fields.retain(|field| field.id != field_id);
            self.diagram.relationships.retain(|relation| {
                relation.from_field != field_id && relation.to_field != field_id
            });
            changed = true;
        }
        if changed {
            self.record_snapshot(before);
        }
        if let Some(field_id) = next_selection {
            self.selection = Selection::Field(table_id.to_owned(), field_id);
        }
    }

    fn edit_relationship(&mut self, ui: &mut egui::Ui, id: &str) {
        let before = self.diagram.clone();
        let mut changed = false;
        let tables: Vec<_> = self
            .diagram
            .tables
            .iter()
            .map(|table| (table.id.clone(), table.name.clone()))
            .collect();
        let Some(relation) = self
            .diagram
            .relationships
            .iter_mut()
            .find(|relation| relation.id == id)
        else {
            self.selection = Selection::None;
            return;
        };
        ui.label("RELATIONSHIP");
        changed |= edit_text(ui, "Name", &mut relation.name);
        ui.label("Foreign-key table");
        changed |= combo_table(ui, "rel_from_table", &tables, &mut relation.from_table);
        let from_fields = table_fields(&self.diagram.tables, &relation.from_table);
        changed |= combo_field(ui, "rel_from_field", &from_fields, &mut relation.from_field);
        ui.label("Referenced table");
        changed |= combo_table(ui, "rel_to_table", &tables, &mut relation.to_table);
        let to_fields = table_fields(&self.diagram.tables, &relation.to_table);
        changed |= combo_field(ui, "rel_to_field", &to_fields, &mut relation.to_field);
        egui::ComboBox::from_id_salt("relation_cardinality")
            .selected_text(relation.cardinality.label())
            .show_ui(ui, |ui| {
                for cardinality in [Cardinality::OneToOne, Cardinality::OneToMany, Cardinality::ManyToOne] {
                    changed |= ui.selectable_value(&mut relation.cardinality, cardinality, cardinality.label()).changed();
                }
            });
        changed |= edit_text(ui, "ON UPDATE", &mut relation.on_update);
        changed |= edit_text(ui, "ON DELETE", &mut relation.on_delete);
        if changed {
            self.record_snapshot(before);
        }
    }

    fn edit_note(&mut self, ui: &mut egui::Ui, id: &str) {
        let before = self.diagram.clone();
        let Some(note) = self.diagram.notes.iter_mut().find(|note| note.id == id) else {
            self.selection = Selection::None;
            return;
        };
        let mut changed = edit_text(ui, "Title", &mut note.title)
            | edit_text(ui, "Color", &mut note.color);
        changed |= edit_multiline(ui, "Text", &mut note.text, 7);
        changed |= edit_number(ui, "Width", &mut note.width, 120.0, 900.0);
        changed |= edit_number(ui, "Height", &mut note.height, 80.0, 900.0);
        if changed {
            self.record_snapshot(before);
        }
    }

    fn edit_area(&mut self, ui: &mut egui::Ui, id: &str) {
        let before = self.diagram.clone();
        let Some(area) = self.diagram.areas.iter_mut().find(|area| area.id == id) else {
            self.selection = Selection::None;
            return;
        };
        let mut changed = edit_text(ui, "Name", &mut area.name)
            | edit_text(ui, "Color", &mut area.color);
        changed |= edit_number(ui, "Width", &mut area.width, 120.0, 2000.0);
        changed |= edit_number(ui, "Height", &mut area.height, 100.0, 2000.0);
        if changed {
            self.record_snapshot(before);
        }
    }

    fn edit_enum(&mut self, ui: &mut egui::Ui, id: &str) {
        let before = self.diagram.clone();
        let Some(item) = self.diagram.enums.iter_mut().find(|item| item.id == id) else {
            self.selection = Selection::None;
            return;
        };
        let mut changed = edit_text(ui, "Name", &mut item.name)
            | edit_text(ui, "Comment", &mut item.comment);
        let mut values = item.values.join(", ");
        if edit_text(ui, "Values", &mut values) {
            item.values = values
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .collect();
            changed = true;
        }
        if changed {
            self.record_snapshot(before);
        }
    }

    fn edit_view(&mut self, ui: &mut egui::Ui, id: &str) {
        let before = self.diagram.clone();
        let Some(view) = self.diagram.views.iter_mut().find(|view| view.id == id) else {
            self.selection = Selection::None;
            return;
        };
        let mut changed = edit_text(ui, "Name", &mut view.name);
        changed |= ui.checkbox(&mut view.materialized, "Materialized view").changed();
        changed |= edit_number(ui, "Width", &mut view.width, 140.0, 1000.0);
        changed |= edit_multiline(ui, "Query", &mut view.query, 12);
        if changed {
            self.record_snapshot(before);
        }
    }

    fn edit_custom_type(&mut self, ui: &mut egui::Ui, index: usize) {
        if index >= self.diagram.custom_types.len() {
            self.selection = Selection::None;
            return;
        }
        let before = self.diagram.clone();
        let item = &mut self.diagram.custom_types[index];
        let mut changed = edit_text(ui, "Name", &mut item.name)
            | edit_text(ui, "SQL type", &mut item.sql_type)
            | edit_text(ui, "Color", &mut item.color);
        if changed {
            self.record_snapshot(before);
        }
    }

    fn canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("＋ Table").clicked() {
                    self.add_table();
                }
                if ui.button("＋ Note").clicked() {
                    self.add_note();
                }
                if ui.button("Arrange").clicked() {
                    self.auto_layout();
                }
                ui.separator();
                if ui.button("−").clicked() {
                    self.zoom = (self.zoom - 0.1).clamp(0.35, 2.2);
                }
                ui.add(egui::Slider::new(&mut self.zoom, 0.35..=2.2).show_value(false));
                if ui.button("＋").clicked() {
                    self.zoom = (self.zoom + 0.1).clamp(0.35, 2.2);
                }
                ui.label(format!("{}%", (self.zoom * 100.0).round() as u32));
                ui.separator();
                if ui.selectable_label(self.show_grid, "Grid").clicked() {
                    self.show_grid = !self.show_grid;
                }
                if ui.selectable_label(self.snap_grid, "Snap").clicked() {
                    self.snap_grid = !self.snap_grid;
                }
                if ui.button("SQL").clicked() {
                    self.sql_preview = export_sql(&self.diagram);
                    self.show_sql_window = true;
                }
            });
            ui.separator();
            let available = ui.available_size().max(Vec2::splat(1.0));
            let (response, painter) = ui.allocate_painter(available, Sense::click_and_drag());
            self.paint_canvas(ctx, &response, &painter);
        });
    }

    fn paint_canvas(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        painter: &egui::Painter,
    ) {
        let canvas = response.rect;
        let dark = self.dark_mode;
        let background = if dark {
            Color32::from_rgb(27, 31, 37)
        } else {
            Color32::from_rgb(248, 250, 252)
        };
        painter.rect_filled(canvas, 0.0, background);
        if self.show_grid {
            self.paint_grid(canvas, painter, dark);
        }

        for area in &self.diagram.areas {
            let rect = self.entity_rect(canvas, area.x, area.y, area.width, area.height);
            let color = parse_color(&area.color).unwrap_or(Color32::from_rgb(95, 155, 190));
            painter.rect_filled(rect, 9.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), if dark { 22 } else { 28 }));
            painter.rect_stroke(rect, 9.0, Stroke::new(1.5, color), egui::StrokeKind::Inside);
            painter.text(
                rect.left_top() + Vec2::new(11.0, 7.0),
                Align2::LEFT_TOP,
                &area.name,
                FontId::proportional(14.0 * self.zoom.clamp(0.8, 1.2)),
                color,
            );
        }

        for relation in &self.diagram.relationships {
            let Some((from_table, from_field)) = resolve_field(&self.diagram, &relation.from_table, &relation.from_field) else {
                continue;
            };
            let Some((to_table, to_field)) = resolve_field(&self.diagram, &relation.to_table, &relation.to_field) else {
                continue;
            };
            let start = self.field_anchor(canvas, from_table, from_field, true);
            let end = self.field_anchor(canvas, to_table, to_field, false);
            let middle_x = (start.x + end.x) / 2.0;
            let stroke = Stroke::new(
                if self.selection == Selection::Relationship(relation.id.clone()) { 2.8 } else { 1.7 },
                if self.selection == Selection::Relationship(relation.id.clone()) {
                    Color32::from_rgb(240, 171, 49)
                } else if dark {
                    Color32::from_rgb(145, 163, 179)
                } else {
                    Color32::from_rgb(105, 121, 135)
                },
            );
            painter.line_segment([start, Pos2::new(middle_x, start.y)], stroke);
            painter.line_segment([Pos2::new(middle_x, start.y), Pos2::new(middle_x, end.y)], stroke);
            painter.line_segment([Pos2::new(middle_x, end.y), end], stroke);
            painter.circle_filled(end, 3.2, stroke.color);
            painter.text(
                Pos2::new(middle_x + 4.0, (start.y + end.y) / 2.0 - 4.0),
                Align2::LEFT_CENTER,
                relation.cardinality.label(),
                FontId::proportional(10.0),
                stroke.color,
            );
        }

        for table in &self.diagram.tables {
            let table_rect = self.table_rect(canvas, table);
            let header_height = TABLE_HEADER * self.zoom;
            let row_height = FIELD_ROW * self.zoom;
            let selected = matches!(self.selection, Selection::Table(ref id) if id == &table.id)
                || matches!(self.selection, Selection::Field(ref id, _) if id == &table.id);
            painter.rect_filled(
                table_rect,
                7.0,
                if dark { Color32::from_rgb(44, 49, 56) } else { Color32::WHITE },
            );
            painter.rect_stroke(
                table_rect,
                7.0,
                Stroke::new(
                    if selected { 2.5 } else { 1.0 },
                    if selected { Color32::from_rgb(243, 163, 62) } else { Color32::from_rgb(190, 201, 210) },
                ),
                egui::StrokeKind::Inside,
            );
            let header_rect = Rect::from_min_size(table_rect.min, Vec2::new(table_rect.width(), header_height));
            let header_color = parse_color(&table.color).unwrap_or(Color32::from_rgb(40, 111, 134));
            painter.rect_filled(header_rect, 7.0, header_color);
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(header_rect.left(), header_rect.bottom() - 7.0),
                    header_rect.right_bottom(),
                ),
                0.0,
                header_color,
            );
            painter.text(
                header_rect.left_center() + Vec2::new(12.0, 0.0),
                Align2::LEFT_CENTER,
                &table.name,
                FontId::proportional((14.0 * self.zoom).clamp(11.0, 17.0)),
                Color32::WHITE,
            );
            if !table.collapsed {
                for (index, field) in table.fields.iter().enumerate() {
                    let y = table_rect.top() + header_height + index as f32 * row_height;
                    if self.selection == Selection::Field(table.id.clone(), field.id.clone()) {
                        painter.rect_filled(
                            Rect::from_min_size(
                                Pos2::new(table_rect.left() + 1.0, y),
                                Vec2::new(table_rect.width() - 2.0, row_height),
                            ),
                            0.0,
                            if dark { Color32::from_rgb(71, 72, 64) } else { Color32::from_rgb(255, 246, 220) },
                        );
                    }
                    if index > 0 {
                        painter.line_segment(
                            [Pos2::new(table_rect.left() + 8.0, y), Pos2::new(table_rect.right() - 8.0, y)],
                            Stroke::new(0.5, if dark { Color32::from_gray(72) } else { Color32::from_gray(230) }),
                        );
                    }
                    let key_mark = if field.primary_key { "◆ " } else if field.unique { "◇ " } else { "" };
                    painter.text(
                        Pos2::new(table_rect.left() + 10.0, y + row_height / 2.0),
                        Align2::LEFT_CENTER,
                        format!("{key_mark}{}", field.name),
                        FontId::proportional((12.0 * self.zoom).clamp(9.0, 15.0)),
                        if field.primary_key { Color32::from_rgb(242, 165, 48) } else if dark { Color32::from_gray(225) } else { Color32::from_gray(45) },
                    );
                    painter.text(
                        Pos2::new(table_rect.right() - 10.0, y + row_height / 2.0),
                        Align2::RIGHT_CENTER,
                        display_type(field),
                        FontId::proportional((10.5 * self.zoom).clamp(8.5, 13.0)),
                        if dark { Color32::from_gray(165) } else { Color32::from_gray(115) },
                    );
                }
            }
        }

        for note in &self.diagram.notes {
            let rect = self.entity_rect(canvas, note.x, note.y, note.width, note.height);
            let color = parse_color(&note.color).unwrap_or(Color32::from_rgb(246, 223, 130));
            painter.rect_filled(rect, 4.0, color);
            painter.rect_stroke(
                rect,
                4.0,
                Stroke::new(
                    if self.selection == Selection::Note(note.id.clone()) { 2.5 } else { 1.0 },
                    if self.selection == Selection::Note(note.id.clone()) { Color32::from_rgb(239, 154, 43) } else { Color32::from_rgb(212, 190, 103) },
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                rect.left_top() + Vec2::new(9.0, 8.0),
                Align2::LEFT_TOP,
                &note.title,
                FontId::proportional(13.0),
                Color32::from_rgb(58, 49, 18),
            );
            painter.text(
                rect.left_top() + Vec2::new(9.0, 29.0),
                Align2::LEFT_TOP,
                &note.text,
                FontId::proportional(11.5),
                Color32::from_rgb(58, 49, 18),
            );
        }

        for view in &self.diagram.views {
            let rect = self.entity_rect(canvas, view.x, view.y, view.width, 68.0);
            painter.rect_filled(rect, 6.0, if dark { Color32::from_rgb(48, 50, 72) } else { Color32::from_rgb(239, 241, 255) });
            painter.rect_stroke(rect, 6.0, Stroke::new(1.4, Color32::from_rgb(123, 133, 232)), egui::StrokeKind::Inside);
            painter.text(rect.left_top() + Vec2::new(10.0, 8.0), Align2::LEFT_TOP, format!("VIEW · {}", view.name), FontId::proportional(13.0), Color32::from_rgb(103, 87, 190));
            painter.text(rect.left_top() + Vec2::new(10.0, 35.0), Align2::LEFT_TOP, view.query.chars().take(32).collect::<String>(), FontId::proportional(10.5), if dark { Color32::LIGHT_GRAY } else { Color32::DARK_GRAY });
        }

        self.handle_canvas_input(ctx, response, canvas);
        if self.tool == Tool::Relationship {
            let message = if self.pending_relation_table.is_some() {
                "Choose the referenced table"
            } else {
                "Choose the foreign-key table"
            };
            painter.text(
                canvas.left_top() + Vec2::new(14.0, 12.0),
                Align2::LEFT_TOP,
                message,
                FontId::proportional(13.0),
                if dark { Color32::WHITE } else { Color32::from_gray(60) },
            );
        }
    }

    fn paint_grid(&self, rect: Rect, painter: &egui::Painter, dark: bool) {
        let spacing = 24.0 * self.zoom;
        if spacing < 5.0 {
            return;
        }
        let color = if dark { Color32::from_gray(47) } else { Color32::from_gray(232) };
        let offset_x = self.canvas_pan.x.rem_euclid(spacing);
        let offset_y = self.canvas_pan.y.rem_euclid(spacing);
        let mut x = rect.left() + offset_x;
        while x < rect.right() {
            painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(0.5, color));
            x += spacing;
        }
        let mut y = rect.top() + offset_y;
        while y < rect.bottom() {
            painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(0.5, color));
            y += spacing;
        }
    }

    fn entity_rect(&self, canvas: Rect, x: f32, y: f32, width: f32, height: f32) -> Rect {
        let min = Pos2::new(
            canvas.left() + self.canvas_pan.x + x * self.zoom,
            canvas.top() + self.canvas_pan.y + y * self.zoom,
        );
        Rect::from_min_size(min, Vec2::new(width * self.zoom, height * self.zoom))
    }

    fn table_rect(&self, canvas: Rect, table: &Table) -> Rect {
        let height = TABLE_HEADER + if table.collapsed { 0.0 } else { FIELD_ROW * table.fields.len() as f32 };
        self.entity_rect(canvas, table.x, table.y, table.width, height)
    }

    fn field_anchor(&self, canvas: Rect, table: &Table, field: &Field, right: bool) -> Pos2 {
        let index = table.fields.iter().position(|candidate| candidate.id == field.id).unwrap_or(0);
        let rect = self.table_rect(canvas, table);
        Pos2::new(
            if right { rect.right() } else { rect.left() },
            rect.top() + (TABLE_HEADER + index as f32 * FIELD_ROW + FIELD_ROW / 2.0) * self.zoom,
        )
    }

    fn hit_test(&self, canvas: Rect, point: Pos2) -> Selection {
        for table in self.diagram.tables.iter().rev() {
            let rect = self.table_rect(canvas, table);
            if rect.contains(point) {
                if !table.collapsed && point.y >= rect.top() + TABLE_HEADER * self.zoom {
                    let index = ((point.y - rect.top() - TABLE_HEADER * self.zoom)
                        / (FIELD_ROW * self.zoom)) as usize;
                    if let Some(field) = table.fields.get(index) {
                        return Selection::Field(table.id.clone(), field.id.clone());
                    }
                }
                return Selection::Table(table.id.clone());
            }
        }
        for note in self.diagram.notes.iter().rev() {
            if self.entity_rect(canvas, note.x, note.y, note.width, note.height).contains(point) {
                return Selection::Note(note.id.clone());
            }
        }
        for view in self.diagram.views.iter().rev() {
            if self.entity_rect(canvas, view.x, view.y, view.width, 68.0).contains(point) {
                return Selection::View(view.id.clone());
            }
        }
        for area in self.diagram.areas.iter().rev() {
            if self.entity_rect(canvas, area.x, area.y, area.width, area.height).contains(point) {
                return Selection::Area(area.id.clone());
            }
        }
        for relation in self.diagram.relationships.iter().rev() {
            if let (Some((from_table, from_field)), Some((to_table, to_field))) = (
                resolve_field(&self.diagram, &relation.from_table, &relation.from_field),
                resolve_field(&self.diagram, &relation.to_table, &relation.to_field),
            ) {
                let start = self.field_anchor(canvas, from_table, from_field, true);
                let end = self.field_anchor(canvas, to_table, to_field, false);
                if point_near_segment(point, start, end, 8.0) {
                    return Selection::Relationship(relation.id.clone());
                }
            }
        }
        Selection::None
    }

    fn handle_canvas_input(&mut self, ctx: &egui::Context, response: &egui::Response, canvas: Rect) {
        if response.drag_started() {
            if let Some(point) = response.interact_pointer_pos() {
                let hit = self.hit_test(canvas, point);
                if self.tool == Tool::Pan || matches!(hit, Selection::None) {
                    self.dragging_pan = true;
                    self.drag_selection = None;
                } else if self.tool == Tool::Select {
                    self.selection = hit.clone();
                    let movable = match &hit {
                        Selection::Table(id) | Selection::Field(id, _) => self
                            .diagram
                            .tables
                            .iter()
                            .find(|table| &table.id == id)
                            .is_some_and(|table| !table.locked),
                        Selection::Note(_) | Selection::Area(_) | Selection::View(_) => true,
                        _ => false,
                    };
                    if movable {
                        self.record_undo();
                        self.drag_selection = Some(hit);
                    }
                }
            }
        }

        if response.dragged() {
            let delta = ctx.input(|input| input.pointer.delta()) / self.zoom;
            if self.dragging_pan {
                self.canvas_pan += delta * self.zoom;
            } else if let Some(selection) = self.drag_selection.clone() {
                self.move_selection(selection, delta);
            }
            self.dirty = true;
        }

        if response.clicked() {
            if let Some(point) = response.interact_pointer_pos() {
                let hit = self.hit_test(canvas, point);
                if self.tool == Tool::Relationship {
                    self.handle_relation_click(hit);
                } else if self.tool == Tool::Select {
                    self.selection = hit;
                } else {
                    self.selection = hit;
                }
            }
        }

        if ctx.input(|input| input.pointer.any_released()) {
            self.drag_selection = None;
            self.dragging_pan = false;
        }

        if response.hovered() {
            let scroll = ctx.input(|input| input.raw_scroll_delta.y);
            let ctrl = ctx.input(|input| input.modifiers.ctrl || input.modifiers.command);
            if ctrl && scroll.abs() > 0.0 {
                self.zoom = (self.zoom + scroll * 0.001).clamp(0.35, 2.2);
            }
        }
    }

    fn record_undo(&mut self) {
        self.record_snapshot(self.diagram.clone());
    }

    fn record_snapshot(&mut self, snapshot: Diagram) {
        self.undo_stack.push(snapshot);
        if self.undo_stack.len() > HISTORY_LIMIT {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    fn undo(&mut self) {
        if let Some(previous) = self.undo_stack.pop() {
            self.redo_stack.push(self.diagram.clone());
            self.diagram = previous;
            self.selection = Selection::None;
            self.dirty = true;
            self.status = "Undo".into();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.diagram.clone());
            self.diagram = next;
            self.selection = Selection::None;
            self.dirty = true;
            self.status = "Redo".into();
        }
    }

    fn add_table(&mut self) {
        self.record_undo();
        let index = self.diagram.tables.len();
        let mut table = Table::default();
        table.name = unique_name(
            &format!("table_{}", index + 1),
            self.diagram.tables.iter().map(|table| table.name.as_str()),
        );
        table.x = 100.0 + (index % 3) as f32 * 310.0;
        table.y = 90.0 + (index / 3) as f32 * 250.0;
        let id = table.id.clone();
        self.diagram.tables.push(table);
        self.selection = Selection::Table(id);
        self.side_tab = SideTab::Tables;
        self.status = "Table added".into();
    }

    fn add_note(&mut self) {
        self.record_undo();
        let mut note = Note::default();
        note.x = 130.0 + (self.diagram.notes.len() % 3) as f32 * 260.0;
        note.y = 130.0 + (self.diagram.notes.len() / 3) as f32 * 190.0;
        let id = note.id.clone();
        self.diagram.notes.push(note);
        self.selection = Selection::Note(id);
        self.side_tab = SideTab::Notes;
    }

    fn add_area(&mut self) {
        self.record_undo();
        let mut area = Area::default();
        area.x = 70.0 + self.diagram.areas.len() as f32 * 28.0;
        area.y = 70.0 + self.diagram.areas.len() as f32 * 28.0;
        let id = area.id.clone();
        self.diagram.areas.push(area);
        self.selection = Selection::Area(id);
        self.side_tab = SideTab::Areas;
    }

    fn add_enum(&mut self) {
        self.record_undo();
        let item = EnumType::default();
        let id = item.id.clone();
        self.diagram.enums.push(item);
        self.selection = Selection::Enum(id);
        self.side_tab = SideTab::Enums;
    }

    fn add_view(&mut self) {
        self.record_undo();
        let mut view = View::default();
        view.x = 140.0 + self.diagram.views.len() as f32 * 30.0;
        view.y = 140.0 + self.diagram.views.len() as f32 * 30.0;
        let id = view.id.clone();
        self.diagram.views.push(view);
        self.selection = Selection::View(id);
        self.side_tab = SideTab::Views;
    }

    fn add_custom_type(&mut self) {
        self.record_undo();
        let item = CustomType::default();
        let index = self.diagram.custom_types.len();
        self.diagram.custom_types.push(item);
        self.selection = Selection::CustomType(index);
        self.side_tab = SideTab::Types;
    }

    fn handle_relation_click(&mut self, hit: Selection) {
        let table_id = match hit {
            Selection::Table(id) | Selection::Field(id, _) => id,
            _ => return,
        };
        if self.pending_relation_table.is_none() {
            self.pending_relation_table = Some(table_id);
            self.status = "Now select the referenced table".into();
            return;
        }
        let from_table_id = self.pending_relation_table.take().unwrap_or_default();
        if from_table_id == table_id {
            self.status = "Choose two different tables".into();
            return;
        }
        let from_table = self.diagram.tables.iter().find(|table| table.id == from_table_id);
        let to_table = self.diagram.tables.iter().find(|table| table.id == table_id);
        let (Some(from_table), Some(to_table)) = (from_table, to_table) else {
            self.status = "Could not find a table for the relationship".into();
            return;
        };
        let from_field = from_table
            .fields
            .iter()
            .find(|field| !field.primary_key)
            .or_else(|| from_table.fields.first());
        let to_field = to_table
            .fields
            .iter()
            .find(|field| field.primary_key)
            .or_else(|| to_table.fields.first());
        let (Some(from_field), Some(to_field)) = (from_field, to_field) else {
            self.status = "Both tables need at least one field".into();
            return;
        };
        let relation = Relationship {
            id: new_id(),
            name: format!("fk_{}_{}", from_table.name, to_table.name),
            from_table: from_table.id.clone(),
            from_field: from_field.id.clone(),
            to_table: to_table.id.clone(),
            to_field: to_field.id.clone(),
            cardinality: self.relation_cardinality,
            ..Relationship::default()
        };
        let id = relation.id.clone();
        self.record_undo();
        self.diagram.relationships.push(relation);
        self.selection = Selection::Relationship(id);
        self.tool = Tool::Select;
        self.side_tab = SideTab::Relationships;
        self.status = "Relationship created; edit the field mapping in Properties".into();
    }

    fn move_selection(&mut self, selection: Selection, delta: Vec2) {
        let apply_snap = |value: f32, snap: bool| {
            if snap {
                (value / 24.0).round() * 24.0
            } else {
                value
            }
        };
        match selection {
            Selection::Table(id) | Selection::Field(id, _) => {
                if let Some(table) = self.diagram.tables.iter_mut().find(|table| table.id == id) {
                    table.x = apply_snap(table.x + delta.x, self.snap_grid);
                    table.y = apply_snap(table.y + delta.y, self.snap_grid);
                }
            }
            Selection::Note(id) => {
                if let Some(note) = self.diagram.notes.iter_mut().find(|note| note.id == id) {
                    note.x = apply_snap(note.x + delta.x, self.snap_grid);
                    note.y = apply_snap(note.y + delta.y, self.snap_grid);
                }
            }
            Selection::Area(id) => {
                if let Some(area) = self.diagram.areas.iter_mut().find(|area| area.id == id) {
                    area.x = apply_snap(area.x + delta.x, self.snap_grid);
                    area.y = apply_snap(area.y + delta.y, self.snap_grid);
                }
            }
            Selection::View(id) => {
                if let Some(view) = self.diagram.views.iter_mut().find(|view| view.id == id) {
                    view.x = apply_snap(view.x + delta.x, self.snap_grid);
                    view.y = apply_snap(view.y + delta.y, self.snap_grid);
                }
            }
            _ => {}
        }
    }

    fn delete_selection(&mut self) {
        if matches!(self.selection, Selection::None) {
            return;
        }
        self.record_undo();
        match self.selection.clone() {
            Selection::Table(id) => {
                self.diagram.tables.retain(|table| table.id != id);
                self.diagram.relationships.retain(|relation| relation.from_table != id && relation.to_table != id);
            }
            Selection::Field(table_id, field_id) => {
                if let Some(table) = self.diagram.tables.iter_mut().find(|table| table.id == table_id) {
                    if table.fields.len() > 1 {
                        table.fields.retain(|field| field.id != field_id);
                    }
                }
                self.diagram.relationships.retain(|relation| relation.from_field != field_id && relation.to_field != field_id);
            }
            Selection::Relationship(id) => self.diagram.relationships.retain(|item| item.id != id),
            Selection::Note(id) => self.diagram.notes.retain(|item| item.id != id),
            Selection::Area(id) => self.diagram.areas.retain(|item| item.id != id),
            Selection::Enum(id) => self.diagram.enums.retain(|item| item.id != id),
            Selection::View(id) => self.diagram.views.retain(|item| item.id != id),
            Selection::CustomType(index) => {
                if index < self.diagram.custom_types.len() {
                    self.diagram.custom_types.remove(index);
                }
            }
            Selection::None => {}
        }
        self.selection = Selection::None;
        self.status = "Selection deleted".into();
    }

    fn duplicate_selection(&mut self) {
        let Selection::Table(id) = self.selection.clone() else {
            return;
        };
        let Some(mut table) = self.diagram.tables.iter().find(|table| table.id == id).cloned() else {
            return;
        };
        self.record_undo();
        table.id = new_id();
        table.name = format!("{}_copy", table.name);
        table.x += 36.0;
        table.y += 36.0;
        for field in &mut table.fields {
            field.id = new_id();
        }
        self.selection = Selection::Table(table.id.clone());
        self.diagram.tables.push(table);
        self.status = "Table duplicated".into();
    }

    fn auto_layout(&mut self) {
        if self.diagram.tables.is_empty() {
            return;
        }
        self.record_undo();
        let ids: Vec<_> = self.diagram.tables.iter().map(|table| table.id.clone()).collect();
        let mut levels: std::collections::HashMap<String, usize> = ids.iter().map(|id| (id.clone(), 0)).collect();
        for _ in 0..ids.len() {
            let mut changed = false;
            for relation in &self.diagram.relationships {
                let from = *levels.get(&relation.from_table).unwrap_or(&0);
                let next = from.saturating_add(1);
                if let Some(level) = levels.get_mut(&relation.to_table) {
                    if *level < next {
                        *level = next;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut rows = std::collections::HashMap::<usize, usize>::new();
        let mut ordering: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(index, id)| (index, id.clone(), *levels.get(id).unwrap_or(&0)))
            .collect();
        ordering.sort_by_key(|(index, _, level)| (*level, *index));
        for (_, id, level) in ordering {
            let row = rows.entry(level).or_insert(0);
            if let Some(table) = self.diagram.tables.iter_mut().find(|table| table.id == id) {
                table.x = 80.0 + level as f32 * 360.0;
                table.y = 80.0 + *row as f32 * 250.0;
            }
            *row += 1;
        }
        self.fit_canvas();
        self.status = "Tables arranged by relationship".into();
    }

    fn fit_canvas(&mut self) {
        let mut min_x: f32 = 0.0;
        let mut min_y: f32 = 0.0;
        for table in &self.diagram.tables {
            min_x = min_x.min(table.x);
            min_y = min_y.min(table.y);
        }
        self.canvas_pan = Vec2::new(50.0 - min_x * self.zoom, 50.0 - min_y * self.zoom);
    }

    fn new_project(&mut self) {
        self.diagram = Diagram::default();
        self.project_path = None;
        self.selection = Selection::None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.zoom = 1.0;
        self.canvas_pan = Vec2::new(80.0, 40.0);
        self.dirty = true;
        self.status = "New local diagram".into();
    }

    fn open_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Schema Designer / drawDB", &["drawdb", "json"])
            .pick_file()
        else {
            return;
        };
        let result = fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).map_err(|error| error.to_string()))
            .and_then(|value| Diagram::from_json(value).map_err(|error| error.to_string()));
        match result {
            Ok(mut diagram) => {
                diagram.normalize();
                self.diagram = diagram;
                self.project_path = Some(path);
                self.selection = Selection::None;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.dirty = false;
                self.fit_canvas();
                self.status = "Diagram opened from disk".into();
                self.autosave();
            }
            Err(error) => self.status = format!("Could not open diagram: {error}"),
        }
    }

    fn save_project(&mut self, save_as: bool) {
        let selected = if save_as || self.project_path.is_none() {
            rfd::FileDialog::new()
                .add_filter("Schema Designer diagram", &["drawdb"])
                .set_file_name(format!("{}.drawdb", safe_filename(&self.diagram.name)))
                .save_file()
        } else {
            self.project_path.clone()
        };
        let Some(mut path) = selected else { return };
        if path.extension().is_none() {
            path.set_extension("drawdb");
        }
        let result = serde_json::to_vec_pretty(&self.diagram.to_json())
            .map_err(|error| error.to_string())
            .and_then(|bytes| fs::write(&path, bytes).map_err(|error| error.to_string()));
        match result {
            Ok(()) => {
                self.project_path = Some(path);
                self.dirty = false;
                self.status = "Diagram saved to disk".into();
                self.autosave();
            }
            Err(error) => self.status = format!("Could not save diagram: {error}"),
        }
    }

    fn export_to_file(&mut self, kind: &str) {
        let (description, extension, content) = match kind {
            "sql" => ("SQL script", "sql", export_sql(&self.diagram)),
            "dbml" => ("DBML schema", "dbml", export_dbml(&self.diagram)),
            "svg" => ("SVG diagram", "svg", export_svg(&self.diagram, self.show_grid)),
            "mermaid" => ("Mermaid ER diagram", "mmd", export_mermaid(&self.diagram)),
            _ => ("Markdown documentation", "md", export_markdown(&self.diagram)),
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter(description, &[extension])
            .set_file_name(format!("{}.{}", safe_filename(&self.diagram.name), extension))
            .save_file()
        else { return };
        match fs::write(&path, content) {
            Ok(()) => self.status = format!("Exported to {}", path.display()),
            Err(error) => self.status = format!("Export failed: {error}"),
        }
    }

    fn import_sql_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("SQL script", &["sql", "txt"]).pick_file() else { return };
        match fs::read_to_string(&path) {
            Ok(source) => self.apply_sql_import(&source, &file_stem(&path)),
            Err(error) => self.status = format!("Could not read SQL file: {error}"),
        }
    }

    fn import_dbml_file(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("DBML schema", &["dbml", "txt"]).pick_file() else { return };
        match fs::read_to_string(&path) {
            Ok(source) => self.apply_dbml_import(&source, &file_stem(&path)),
            Err(error) => self.status = format!("Could not read DBML file: {error}"),
        }
    }

    fn apply_sql_import(&mut self, source: &str, title: &str) {
        let report = import_sql(source, title);
        self.record_undo();
        self.diagram = report.diagram;
        self.project_path = None;
        self.selection = Selection::None;
        self.fit_canvas();
        self.status = if report.warnings.is_empty() { "SQL imported; review tables and relationships".into() } else { report.warnings.join(" · ") };
    }

    fn apply_dbml_import(&mut self, source: &str, title: &str) {
        let report = import_dbml(source, title);
        self.record_undo();
        self.diagram = report.diagram;
        self.project_path = None;
        self.selection = Selection::None;
        self.fit_canvas();
        self.status = if report.warnings.is_empty() { "DBML imported".into() } else { report.warnings.join(" · ") };
    }

    fn autosave(&mut self) {
        let Some(path) = autosave_path() else {
            self.status = "Local autosave path is unavailable".into();
            return;
        };
        let result = serde_json::to_vec_pretty(&self.diagram.to_json())
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                }
                fs::write(path, bytes).map_err(|error| error.to_string())
            });
        match result {
            Ok(()) => {
                self.last_autosave = Instant::now();
                self.dirty = false;
            }
            Err(error) => self.status = format!("Local autosave failed: {error}"),
        }
    }

    fn bottom_status(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").exact_height(27.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(self.project_path.as_ref().map(|path| path.display().to_string()).unwrap_or_else(|| "Local draft".into()));
                });
            });
        });
    }

    fn modal_windows(&mut self, ctx: &egui::Context) {
        if self.show_sql_window {
            let mut open = true;
            egui::Window::new("Generated SQL").open(&mut open).default_width(750.0).default_height(520.0).resizable(true).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.diagram.database.label());
                    if ui.button("Refresh").clicked() { self.sql_preview = export_sql(&self.diagram); }
                    if ui.button("Export SQL…").clicked() { self.export_to_file("sql"); }
                });
                ui.add(egui::TextEdit::multiline(&mut self.sql_preview).code_editor().desired_rows(25).desired_width(f32::INFINITY));
            });
            self.show_sql_window = open;
        }
        if self.show_sql_import {
            let mut open = true;
            let mut import_clicked = false;
            egui::Window::new("Import SQL").open(&mut open).default_width(760.0).default_height(540.0).resizable(true).show(ctx, |ui| {
                ui.label("Paste CREATE TABLE statements. Import runs entirely on this device.");
                ui.add(egui::TextEdit::multiline(&mut self.sql_import_text).code_editor().desired_rows(22).desired_width(f32::INFINITY));
                import_clicked = ui.button("Import diagram").clicked();
            });
            self.show_sql_import = open;
            if import_clicked {
                let source = self.sql_import_text.clone();
                self.apply_sql_import(&source, "Imported SQL");
                self.show_sql_import = false;
            }
        }
    }
}

impl eframe::App for SchemaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode { egui::Visuals::dark() } else { egui::Visuals::light() });
        self.update_shortcuts(ctx);
        self.top_menu(ctx);
        self.bottom_status(ctx);
        self.sidebar(ctx);
        self.inspector(ctx);
        self.canvas(ctx);
        self.modal_windows(ctx);
        if self.dirty && self.last_autosave.elapsed() > Duration::from_millis(600) { self.autosave(); }
        if self.dirty { ctx.request_repaint_after(Duration::from_millis(120)); }
    }
}

fn edit_text(ui: &mut egui::Ui, label: &str, value: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        changed = ui.text_edit_singleline(value).changed();
    });
    changed
}

fn edit_multiline(ui: &mut egui::Ui, label: &str, value: &mut String, rows: usize) -> bool {
    ui.label(label);
    ui.add(
        egui::TextEdit::multiline(value)
            .desired_rows(rows)
            .desired_width(f32::INFINITY),
    )
    .changed()
}

fn edit_number(ui: &mut egui::Ui, label: &str, value: &mut f32, min: f32, max: f32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        changed = ui
            .add(egui::DragValue::new(value).speed(1.0).range(min..=max))
            .changed();
    });
    changed
}

fn combo_table(
    ui: &mut egui::Ui,
    id: &str,
    tables: &[(String, String)],
    selected: &mut String,
) -> bool {
    let label = tables
        .iter()
        .find(|(table_id, _)| table_id == selected)
        .map(|(_, name)| name.as_str())
        .unwrap_or("Choose table");
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (table_id, name) in tables {
                changed |= ui.selectable_value(selected, table_id.clone(), name).changed();
            }
        });
    changed
}

fn combo_field(
    ui: &mut egui::Ui,
    id: &str,
    fields: &[(String, String)],
    selected: &mut String,
) -> bool {
    let label = fields
        .iter()
        .find(|(field_id, _)| field_id == selected)
        .map(|(_, name)| name.as_str())
        .unwrap_or("Choose field");
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (field_id, name) in fields {
                changed |= ui.selectable_value(selected, field_id.clone(), name).changed();
            }
        });
    changed
}

fn table_fields(tables: &[Table], table_id: &str) -> Vec<(String, String)> {
    tables
        .iter()
        .find(|table| table.id == table_id)
        .map(|table| {
            table
                .fields
                .iter()
                .map(|field| (field.id.clone(), field.name.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn resolve_field<'a>(
    diagram: &'a Diagram,
    table_id: &str,
    field_id: &str,
) -> Option<(&'a Table, &'a Field)> {
    let table = diagram.tables.iter().find(|table| table.id == table_id)?;
    let field = table.fields.iter().find(|field| field.id == field_id)?;
    Some((table, field))
}

fn display_type(field: &Field) -> String {
    if field.size.trim().is_empty() || field.data_type.contains('(') {
        field.data_type.clone()
    } else {
        format!("{}({})", field.data_type, field.size)
    }
}

fn parse_color(value: &str) -> Option<Color32> {
    let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if hex.len() != 6 {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(red, green, blue))
}

fn point_near_segment(point: Pos2, start: Pos2, end: Pos2, tolerance: f32) -> bool {
    let middle_x = (start.x + end.x) / 2.0;
    distance_to_segment(point, start, Pos2::new(middle_x, start.y)) <= tolerance
        || distance_to_segment(point, Pos2::new(middle_x, start.y), Pos2::new(middle_x, end.y)) <= tolerance
        || distance_to_segment(point, Pos2::new(middle_x, end.y), end) <= tolerance
}

fn distance_to_segment(point: Pos2, start: Pos2, end: Pos2) -> f32 {
    let segment = end - start;
    let length_squared = segment.length_sq();
    if length_squared <= f32::EPSILON {
        return point.distance(start);
    }
    let fraction = ((point - start).dot(segment) / length_squared).clamp(0.0, 1.0);
    point.distance(start + segment * fraction)
}

fn autosave_path() -> Option<PathBuf> {
    ProjectDirs::from("io", "Schema Designer", "Schema Designer")
        .map(|directories| directories.data_local_dir().join("autosave.drawdb"))
}

fn safe_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|character| {
            if matches!(character, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                || character.is_control()
            {
                '_'
            } else {
                character
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.');
    if cleaned.is_empty() {
        "diagram".into()
    } else {
        cleaned.into()
    }
}

fn file_stem(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("Imported diagram")
        .to_owned()
}

fn unique_name<'a>(base: &str, existing: impl Iterator<Item = &'a str>) -> String {
    let names: std::collections::HashSet<String> =
        existing.map(|name| name.to_ascii_lowercase()).collect();
    if !names.contains(&base.to_ascii_lowercase()) {
        return base.to_owned();
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if !names.contains(&candidate.to_ascii_lowercase()) {
            return candidate;
        }
        suffix += 1;
    }
}
