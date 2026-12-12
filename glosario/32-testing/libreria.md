# Librería

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **librería** es un crate **sin `main`**: un conjunto de funciones, structs y traits pensados para que los use otro código. Su archivo principal es `src/lib.rs` (en un programa ejecutable es `src/main.rs`).

```bash
cargo new --lib calc    # crea una librería
cargo new calc          # crea un programa (binario)
```

No se ejecuta con `cargo run`: se usa desde otro crate, que la añade como dependencia. `serde` o `tokio` son librerías.

Un proyecto puede tener los dos: la lógica en `lib.rs` y un `main.rs` pequeño que la usa. Así toda la lógica se puede probar, incluso con tests de integración.

## Ejemplos

```rust
// src/lib.rs
pub fn saludo(nombre: &str) -> String { format!("Hola, {nombre}") }

// src/main.rs
fn main() { println!("{}", mi_crate::saludo("Ana")); }
```

## Para profundizar

Un *library crate* (raíz en `src/lib.rs`) compila a un artefacto reutilizable (`.rlib`) que otros crates enlazan. No tiene punto de entrada; su contrato es la API pública (`pub`).

- **Estructura recomendada para aplicaciones**: toda la lógica en `lib.rs` y un `main.rs` mínimo que la invoca. Así es testeable desde `tests/`, documentable con `cargo doc` y reutilizable desde otros binarios.
- **Nombre**: dentro del paquete, el binario importa la librería por el nombre del paquete (con guiones convertidos en `_`).
- **Estabilidad**: la API pública sigue SemVer. Cambiar una firma, eliminar un `pub` o añadir una variante a un enum sin `#[non_exhaustive]` son cambios incompatibles.
