# Drop

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Drop** es el momento en que Rust **libera** un valor. Ocurre automáticamente cuando su dueño sale de su ámbito, en **orden inverso** a la creación: lo último que se creó es lo primero que se libera.

- `drop(valor)` permite liberarlo **antes** de tiempo.
- Un tipo puede definir qué hacer al liberarse (implementando `Drop`). Así se cierran archivos, conexiones y candados sin escribir código de limpieza.

## Ejemplos

```rust
struct Conexion;
impl Drop for Conexion {
    fn drop(&mut self) { println!("conexión cerrada"); }
}

{
    let _c = Conexion;
    println!("usando conexión");
} // imprime "conexión cerrada" aquí, sin llamarlo tú
```

## Para profundizar

*Drop* es la destrucción determinista de un valor cuando su dueño sale de ámbito. El compilador inserta la llamada en el punto exacto (*drop glue*), que primero ejecuta `Drop::drop` (si el tipo lo implementa) y después destruye recursivamente cada campo.

- **Orden**: las variables locales se destruyen en orden inverso a su declaración; los campos de un struct, en orden de declaración.
- **RAII**: es el patrón para liberar recursos (archivos, sockets, `MutexGuard`, conexiones de un pool) sin `finally` ni `defer`.
- **Restricciones**: no se puede llamar a `x.drop()` a mano; se usa `std::mem::drop(x)`, que simplemente toma la propiedad. `std::mem::forget` evita el drop (es seguro, pero provoca una fuga).
- **Panic durante drop**: provocar un panic dentro de `drop` mientras ya se está deshaciendo la pila por otro panic aborta el proceso.
