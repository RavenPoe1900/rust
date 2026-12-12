# Despacho dinámico

> Lección [27 · dyn, derive y traits estándar](../../samples/27-dyn-derive-traits-estandar/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Despacho** es decidir qué función ejecutar cuando llamas a un método. Hay dos formas:

- **estático** (genéricos): el compilador lo decide **al compilar**, porque sabe el tipo exacto;
- **dinámico** (`dyn Trait`): se decide **mientras el programa corre**, porque el tipo no se conoce hasta entonces.

Para el dinámico, cada `Box<dyn Trait>` lleva un puntero a una **tabla de funciones** (*vtable*) del tipo real. Al llamar a `a.hacer_sonido()`, el programa mira en esa tabla si toca la versión del perro o la del gato. Es algo más lento que el estático, pero permite mezclar tipos.

## Ejemplos

```rust
fn hacer_hablar(a: &dyn Sonido) { a.hablar(); } // se busca en la vtable al ejecutar
fn hacer_hablar_gen<T: Sonido>(a: &T) { a.hablar(); } // resuelto al compilar
```

## Para profundizar

El despacho dinámico resuelve en tiempo de ejecución qué implementación de un método se invoca, a través de una **vtable**: una tabla por cada par (tipo concreto, trait) con punteros a los métodos, el tamaño, la alineación y la función de *drop*.

- **Coste**: una indirección por llamada y, sobre todo, la imposibilidad de hacer *inlining*, que limita otras optimizaciones. En la mayoría de aplicaciones de red o de E/S es despreciable.
- **Despacho estático** (genéricos): se resuelve al compilar, sin indirección, pero con monomorfización.
- **Criterio práctico**: genéricos por defecto; `dyn` cuando se necesita heterogeneidad en ejecución, un tipo no genérico en una API, o reducir el tamaño del binario.
