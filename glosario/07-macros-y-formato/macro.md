# Macro

> Lección [07 · Macros y formato de texto](../../samples/07-macros-y-formato/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **macro** es una herramienta que **escribe código por ti** antes de compilar. Escribes una línea corta y Rust la sustituye por el código completo que hace falta.

Se reconoce porque su nombre termina en **`!`**: `println!`, `format!`, `vec!`.

Existen porque una función recibe siempre el **mismo número** de argumentos, con tipos fijos. `println!` necesita aceptar cualquier cantidad de valores de cualquier tipo (`println!("{} y {}", 1, "dos")`), y eso solo puede hacerlo una macro. Además, como trabaja al compilar, detecta errores (como poner más `{}` que valores) antes de ejecutar el programa.

## Ejemplos

```rust
println!("{} tiene {} años", "Ana", 30); // imprime con formato
let v = vec![1, 2, 3];                   // crea un Vec
let s = format!("id-{}", 7);             // crea un String: "id-7"
```

## Para profundizar

Una macro es código que genera código durante la compilación, operando sobre el árbol de tokens antes del análisis de tipos. Se invoca con `!` y puede aceptar sintaxis que una función no admite (número variable de argumentos, DSLs).

- **Macros declarativas** (`macro_rules!`): reglas de *pattern matching* sobre tokens. Ejemplos: `vec!`, `println!`.
- **Macros procedurales**: funciones Rust que reciben y devuelven un `TokenStream`. Hay tres tipos: *derive* (`#[derive(Serialize)]`), de atributo (`#[tokio::main]`) y tipo función (`sqlx::query!`).
- **Higiene y validación**: `format!`/`println!` validan la cadena de formato al compilar, y los identificadores internos de una macro no colisionan con los tuyos.
