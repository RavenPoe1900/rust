# Método

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **método** es una función que **pertenece a un tipo** y trabaja con una instancia concreta. Se define en un `impl`, su primer parámetro es `self` y se llama con un punto: `rectangulo.area()`.

Ya has usado muchos: `texto.len()`, `texto.push_str(...)`, `numero.checked_add(1)`. Según cómo reciba `self`, puede leer la instancia (`&self`), modificarla (`&mut self`) o consumirla (`self`).

## Ejemplos

```rust
impl Gato {
    fn cumplir_anios(&mut self) { self.edad += 1; }
}

let mut michi = Gato::new("Michi");
michi.maullar();
michi.cumplir_anios();
```

## Para profundizar

Un método es una función asociada cuyo primer parámetro es un receptor (`self`, `&self`, `&mut self`, o variantes como `self: Box<Self>` o `self: Pin<&mut Self>`). Se invoca con la sintaxis `valor.metodo()`.

- **Resolución**: `a.metodo()` es azúcar de `Tipo::metodo(&a)`. El compilador añade automáticamente `&`, `&mut` o `*` (*auto-ref / auto-deref*) para encajar con el receptor.
- **Contrato en la firma**: el tipo de receptor documenta el efecto: `&self` es una consulta, `&mut self` modifica el estado y `self` consume el valor (típico de *builders* y conversiones `into_*`).
- **Métodos de traits**: solo se pueden llamar si el trait está en ámbito (`use`), una fuente común de errores `no method named ... found`.
