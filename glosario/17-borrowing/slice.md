# Slice

> Lección [17 · Referencias y borrowing](../../samples/17-borrowing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **slice** ("rebanada") es una referencia a **un trozo** de una lista o de un texto. No copia nada: apunta dentro del original.

```rust
let numeros = [10, 20, 30, 40];
let medio = &numeros[1..3];   // [20, 30]
```

`&str` es un slice de texto y `&[i32]` un slice de una lista de números. Por eso las funciones que reciben `&str` o `&[T]` aceptan tanto el valor entero como cualquier trozo de él.

## Ejemplos

```rust
let v = [10, 20, 30, 40];
let medio: &[i32] = &v[1..3];   // [20, 30]

let texto = String::from("hola mundo");
let palabra: &str = &texto[0..4]; // "hola"
```

## Para profundizar

Un *slice* `[T]` es una vista a una secuencia contigua de elementos de tipo `T` cuya longitud solo se conoce en ejecución (tipo *dynamically sized*). Por eso siempre se manipula a través de un puntero: `&[T]`, `&mut [T]`, `Box<[T]>`. `str` es el equivalente para UTF-8.

- **Representación**: *fat pointer* de dos palabras (dirección inicial y longitud). Crear un sub-slice no copia ni reserva memoria.
- **Límites**: la indexación por rango comprueba los límites en ejecución (*panic* si se salen). En `&str`, los límites deben caer además en una frontera de carácter UTF-8.
- **API**: es la abstracción común de arrays, `Vec` y `String`; casi todos sus métodos (`iter`, `sort`, `binary_search`, `chunks`, `windows`, `split_at`) se definen sobre el slice.
