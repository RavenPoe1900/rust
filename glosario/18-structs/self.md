# `self`

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

En un método, **`self`** es **la instancia sobre la que se llama**: en `r.area()`, dentro de `area`, `self` es `r`. Es como el `this` de JavaScript, pero se escribe siempre de forma explícita.

- **`&self`**: el método solo **lee** la instancia.
- **`&mut self`**: el método **modifica** la instancia (la variable debe ser `mut`).
- **`self`**: el método **se queda** con la instancia; después ya no se puede usar.

`Self`, con mayúscula, es otra cosa: el **tipo** que se está implementando.

## Ejemplos

```rust
impl Gato {
    fn nombre(&self) -> &str { &self.nombre }        // lee
    fn renombrar(&mut self, n: &str) { self.nombre = n.into(); } // modifica
    fn adoptar(self) -> String { self.nombre }       // consume el gato
}

let mut g = Gato::new("Michi");
g.renombrar("Tom");
let n = g.adoptar();
// g.nombre();  → ERROR: g se movió en adoptar()
```

## Para profundizar

En un método, `self` es el receptor de la llamada y su tipo determina qué puede hacer el método:

- **`&self`**: préstamo compartido; solo lectura (salvo mutabilidad interior). Es el caso más común.
- **`&mut self`**: préstamo exclusivo; puede modificar el estado. Quien llama necesita un enlace `mut`.
- **`self`**: toma la propiedad y consume el valor. Se usa en transformaciones (`into_*`), *builders* encadenados y operaciones que invalidan el objeto (`close`, `finish`).

- **`Self` (mayúscula)** es el tipo que se está implementando, no el valor.
- **`self` en rutas** (`self::modulo`) se refiere al módulo actual y es un concepto distinto.
