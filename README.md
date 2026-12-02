# Schema Designer

Aplicação desktop nativa em Rust para desenhar e documentar esquemas de bases
de dados. Depois de compilada, funciona sem ligação à Internet: não carrega o
drawDB, páginas web ou serviços remotos. O código do drawDB em
`drawdb-main-only-to-analyze/` é apenas uma referência local para formatos e
comportamentos; não é uma dependência da aplicação.

## Funcionalidades

- Diagramas ER com tabelas, campos, chaves primárias, índices e relações.
- Notas, áreas, enums, vistas e tipos personalizados.
- Canvas com seleção, arrastar, zoom, grelha, alinhamento automático e undo/redo.
- Importação de SQL a partir de ficheiro ou texto e importação de DBML.
- Exportação de SQL, DBML, SVG, Mermaid ER e documentação Markdown.
- Geração SQL para Generic SQL, MySQL, MariaDB, PostgreSQL, SQLite, SQL Server
  e Oracle.
- Projetos JSON `.drawdb`, com abrir, guardar e recuperação automática local.
- Interface nativa feita com Rust e egui; não usa navegador ou WebView.

## Compilar

É necessário instalar Rust stable e Cargo. As crates são descarregadas na
primeira compilação; depois de criado o executável, a aplicação não precisa de
Internet para ser utilizada.

### Windows

Instale o toolchain Rust MSVC e os Microsoft C++ Build Tools com o Windows SDK.
No PowerShell, na pasta do projeto:

```powershell
cargo build --release
```

O executável é `target\release\schema-designer.exe`.

### Linux

Instale o Rust stable, o compilador C/C++, o `pkg-config` e as bibliotecas de
desenvolvimento exigidas por eframe e pelo seletor nativo de ficheiros na sua
distribuição. Depois execute:

```bash
cargo build --release
```

O executável é `target/release/schema-designer`.

### macOS

Instale o Rust stable e as Xcode Command Line Tools. Depois execute:

```bash
cargo build --release
```

O executável é `target/release/schema-designer`.

Cada sistema pode compilar o seu executável diretamente. Também é possível
compilar para outro target Rust quando o linker e o SDK desse target estiverem
configurados.

Para executar em modo de desenvolvimento, use `cargo run`.

## Ficheiros

Os diagramas `.drawdb` são JSON e podem ser importados e exportados localmente.
O autosave é guardado na pasta de dados local do sistema operativo. O
importador SQL cobre estruturas comuns, incluindo tabelas, campos, chaves,
relações, índices, enums e vistas; SQL específico de cada fornecedor pode
exigir revisão depois da importação.
