# `dyn Trait`

> Lección [27 · dyn, derive y traits estándar](../../samples/27-dyn-derive-traits-estandar/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`dyn Trait` significa "**algún tipo que cumple este trait, que se sabrá mientras el programa corre**". Siempre va detrás de un puntero, normalmente `Box<dyn Trait>` o `&dyn Trait`.

Sirve sobre todo para guardar **tipos distintos en una misma lista**, cosa que un `Vec` normal no permite:

```rust
let animales: Vec<Box<dyn Sonido>> = vec![Box::new(Perro), Box::new(Gato)];
```

A cambio, cada llamada a un método es un poco más lenta, porque el programa tiene que buscar qué función toca (despacho dinámico). Úsalo solo cuando un genérico no sirva. Es lo más parecido a un array de interfaces en TypeScript.

## Ejemplos

```rust
struct Gato; struct Perro;
impl Sonido for Gato  { fn sonido(&self) -> String { "miau".into() } }
impl Sonido for Perro { fn sonido(&self) -> String { "guau".into() } }

let animales: Vec<Box<dyn Sonido>> = vec![Box::new(Gato), Box::new(Perro)];
for a in &animales { a.hablar(); } // miau, guau
```

## Para profundizar

`dyn Trait` es un **objeto de trait**: un tipo de tamaño dinámico que representa "cualquier valor que implementa `Trait`", con el tipo concreto borrado. Siempre se usa detrás de un puntero (`&dyn T`, `Box<dyn T>`, `Arc<dyn T>`), que es un *fat pointer* formado por un puntero a los datos y un puntero a la vtable.

- **Usos**: colecciones heterogéneas, *plugins*, reducción del tamaño del binario o del tiempo de compilación, y APIs que no deben exponer parámetros genéricos.
- **Compatibilidad con `dyn`** (*dyn compatibility*, antes *object safety*): el trait no puede tener métodos genéricos ni devolver `Self` por valor, entre otras restricciones. Los métodos con `where Self: Sized` quedan excluidos del objeto.
- **Bounds adicionales**: `Box<dyn Error + Send + Sync + 'static>` es la forma habitual para errores que cruzan hilos.
