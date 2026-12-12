# Array

> Lección [11 · Tuplas y arrays](../../samples/11-tuplas-arrays/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **array** es una lista de valores **del mismo tipo** y de **tamaño fijo**, entre corchetes: `["lun", "mar", "mié"]`.

- Se accede por posición empezando en 0: `dias[0]` es `"lun"`.
- `.len()` dice cuántos elementos tiene.
- Si pides una posición que no existe, Rust no te deja: error al compilar o, si la posición se calcula al ejecutar, el programa se detiene (*panic*).

Si necesitas una lista que crezca, usa `Vec` (lección 20).

## Ejemplos

```rust
let dias = ["lun", "mar", "mié"];
let ceros = [0; 5];          // [0, 0, 0, 0, 0]
println!("{}", dias[1]);     // "mar"
println!("{}", dias.len());  // 3
```

## Para profundizar

Un array `[T; N]` es una secuencia contigua de exactamente `N` elementos de tipo `T`, donde `N` es una constante de compilación que forma parte del tipo. Se almacena *inline* (en el stack si es una variable local).

- **Comprobación de límites**: `a[i]` comprueba el índice en ejecución y provoca *panic* si se sale; `a.get(i)` devuelve `Option<&T>`. Con índices constantes el error se detecta al compilar.
- **Coerción a slice**: `&[T; N]` se convierte automáticamente en `&[T]`, por lo que las funciones suelen recibir `&[T]` para aceptar arrays y `Vec` por igual.
- **Const generics**: se puede ser genérico sobre la longitud: `fn f<const N: usize>(a: [u8; N])`.
- **Cuidado**: arrays muy grandes en el stack pueden desbordarlo; para tamaños grandes o dinámicos usa `Vec<T>` o `Box<[T]>`.
