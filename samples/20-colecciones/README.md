# 20 · Colecciones: Vec, String, HashMap

> Rust Book: capítulo 8 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p colecciones` · Tests: `cargo test -p colecciones`

<!-- nav -->
[← 19 · Enums, Option y match](../19-enums/README.md) · [Índice](../../README.md#hoja-de-ruta) · [21 · Manejo de errores →](../21-errores/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **colección** y por qué los arrays no bastan;
- **`Vec`**: la lista que crece (añadir, quitar, buscar, ordenar, recorrer);
- **`String`** a fondo: crear, unir, transformar y dividir texto;
- por qué un texto no se puede indexar con `[0]` (**UTF-8**);
- **`HashMap`**: el diccionario clave → valor, y la **Entry API** para contar;
- otras colecciones: **`HashSet`**, **`BTreeMap`** y **`VecDeque`**, y cuándo usar cada una.

Conviene haber leído las lecciones [16](../16-ownership/README.md) (heap, `String`), [17](../17-borrowing/README.md) (`&` y `&mut`) y [19](../19-enums/README.md) (`Option`).

---

## Conceptos desde cero

### 1. Qué es una colección

Una **colección** es un tipo que guarda **muchos valores** juntos. Ya conoces dos: la tupla y el array (lección 11). Pero tienen un límite importante: su **tamaño es fijo**. Un array de 3 elementos tendrá siempre 3.

En un programa real casi nunca sabes de antemano cuántos datos habrá: productos de un carrito, mensajes de un chat, usuarios registrados. Las colecciones de esta lección **crecen y decrecen** mientras el programa se ejecuta. Por eso guardan sus datos en el **heap** (lección 16).

| Colección | Qué guarda | Equivale en JavaScript a |
|---|---|---|
| `Vec<T>` | una lista ordenada de valores del mismo tipo | `Array` |
| `String` | texto | `string` |
| `HashMap<K, V>` | pares clave → valor | `Map` u objeto `{}` |
| `HashSet<T>` | valores sin repetir | `Set` |

### 2. `Vec`: la lista que crece

Un **`Vec`** (de *vector*) es una lista de valores **del mismo tipo** que puede crecer. Su tipo se escribe `Vec<T>`, donde `T` es el tipo de los elementos: `Vec<i32>` es una lista de enteros, `Vec<String>` una lista de textos.

**Crear un Vec:**

```rust
let mut compras: Vec<String> = Vec::new();  // vacío (hay que decir el tipo)
let notas = vec![7, 9, 6];                  // con valores (la macro vec!, lección 07)
```

**Añadir elementos** con `.push()` (al final). El Vec tiene que ser `mut`:

```rust
let mut compras: Vec<String> = Vec::new();
compras.push(String::from("pan"));
compras.push(String::from("leche"));
println!("{:?} {}", compras, compras.len());
```

```text
["pan", "leche"] 2
```

Todos los elementos deben ser del mismo tipo:

```rust
let v = vec![1, "dos"];
```

```text
error[E0308]: mismatched types
  |     let v = vec![1, "dos"];
  |                     ^^^^^ expected integer, found `&str`
```

#### Leer elementos: `[i]` o `.get(i)`

Hay dos formas, y la diferencia importa:

```rust
let notas = vec![7, 9, 6];
println!("{}", notas[0]);        // la posición 0
println!("{:?}", notas.get(1));  // Some(&9)
println!("{:?}", notas.get(10)); // None: no existe
```

```text
7
Some(9)
None
```

- `notas[i]` da el valor directamente, pero si la posición no existe, **el programa se detiene**:

  ```text
  thread 'main' panicked at src/main.rs:1:73:
  index out of bounds: the len is 3 but the index is 10
  ```

- `notas.get(i)` devuelve un `Option` (lección 19): `Some(valor)` si existe, `None` si no. **Nunca** detiene el programa.

**Regla práctica:** usa `[i]` cuando estés seguro de que la posición existe; `.get(i)` cuando pueda no existir (por ejemplo, si la posición viene del usuario).

#### Modificar, añadir y quitar

```rust
let mut notas = vec![7, 9, 6];
notas[2] = 8;                // cambiar un elemento
notas.push(10);              // añadir al final        → [7, 9, 8, 10]
let ultima = notas.pop();    // quitar el último       → Some(10), quedan [7, 9, 8]
notas.insert(0, 5);          // insertar en posición 0 → [5, 7, 9, 8]
let quitada = notas.remove(1); // quitar la posición 1 → 7, quedan [5, 9, 8]
println!("{:?}", notas);
```

```text
[5, 9, 8]
```

`.pop()` devuelve un `Option` porque el Vec podría estar vacío.

#### Consultar

```rust
let notas = vec![5, 9, 8];
println!("{}", notas.len());          // 3        cuántos hay
println!("{}", notas.is_empty());     // false    ¿está vacío?
println!("{}", notas.contains(&9));   // true     ¿contiene el 9?
println!("{:?}", notas.first());      // Some(5)  el primero
println!("{:?}", notas.last());       // Some(8)  el último
```

#### Recorrer un Vec

Con `for`, y aquí entra lo aprendido en las lecciones 16 y 17: **cómo** recorres decide qué puedes hacer.

```rust
let precios = vec![10, 20, 30];
let mut total = 0;
for p in &precios {      // & → presta cada elemento para leer; precios sigue siendo tuyo
    total += p;
}
println!("{total} {:?}", precios);
```

```text
60 [10, 20, 30]
```

```rust
let mut precios = vec![10, 20, 30];
for p in &mut precios {  // &mut → presta cada elemento para modificar
    *p += 1;             // * = el valor al que apunta (lección 17)
}
println!("{:?}", precios);
```

```text
[11, 21, 31]
```

| Forma | Cada elemento es | Después del bucle |
|---|---|---|
| `for x in &v` | prestado para leer (`&T`) | `v` sigue disponible |
| `for x in &mut v` | prestado para modificar (`&mut T`) | `v` sigue disponible, con los cambios |
| `for x in v` | el valor mismo (se mueve) | `v` **ya no se puede usar** |

#### Ordenar y filtrar

```rust
let mut v = vec![5, 1, 4, 1, 3, 9, 2];
v.sort();                   // ordena          → [1, 1, 2, 3, 4, 5, 9]
v.dedup();                  // quita repetidos consecutivos → [1, 2, 3, 4, 5, 9]
v.retain(|x| *x != 4);      // conserva los que cumplen     → [1, 2, 3, 5, 9]
v.reverse();                // invierte        → [9, 5, 3, 2, 1]
println!("{:?}", v);
```

```text
[9, 5, 3, 2, 1]
```

`retain` recibe una **closure** (una función corta, lección 29): `|x| *x != 4` significa "conserva `x` si es distinto de 4".

Ordenar por un dato concreto con `sort_by_key`:

```rust
let mut personas = vec![("ana", 30), ("luis", 25), ("eva", 35)];
personas.sort_by_key(|p| p.1);   // ordenar por la edad (posición 1 de la tupla)
println!("{:?}", personas);
```

```text
[("luis", 25), ("ana", 30), ("eva", 35)]
```

### 3. `String` a fondo

En la lección 16 viste que `String` es texto propio en el heap y `&str` una vista prestada. Ahora, cómo trabajar con él.

**Crear:**

```rust
let nombre = "Ana";
let s1 = String::from("hola");
let s2 = "hola".to_string();
let s3 = format!("hola, {nombre}");   // la forma más flexible
println!("{s1}|{s2}|{s3}");
```

```text
hola|hola|hola, Ana
```

**Unir textos.** Tres formas:

```rust
let mut s = String::from("hola");
s.push_str(" mundo");      // añadir un texto
s.push('!');               // añadir un carácter
println!("{s}");

let a = String::from("hola");
let b = String::from(" mundo");
let c = a + &b;            // + mueve `a` y toma prestado `b`
println!("{c}");
```

```text
hola mundo!
hola mundo
```

Con `+`, la variable de la izquierda **se mueve** (deja de poder usarse) y la de la derecha va con `&`. Es confuso, así que lo más claro casi siempre es `format!("{a}{b}")`, que no mueve nada.

**Métodos útiles** (todos devuelven un texto nuevo; el original no cambia):

```rust
let t = "  Hola Mundo  ";
println!("[{}]", t.trim());                    // quita espacios de los extremos
println!("[{}]", t.to_uppercase());            // a mayúsculas
println!("{}", t.contains("Mundo"));           // ¿contiene?
println!("[{}]", t.replace("Mundo", "Rust"));  // reemplazar
println!("{}", "Ana".starts_with("A"));        // ¿empieza por?
```

```text
[Hola Mundo]
[  HOLA MUNDO  ]
true
[  Hola Rust  ]
true
```

**Dividir un texto en partes:**

```rust
for p in "el gato negro".split_whitespace() {  // por espacios
    print!("<{p}>");
}
println!();

let partes: Vec<&str> = "a,b,c".split(',').collect();  // por un separador, y juntar en un Vec
println!("{:?}", partes);
```

```text
<el><gato><negro>
["a", "b", "c"]
```

(`.collect()` reúne las partes en una colección; se explica en la [lección 31](../31-consumidores-iterador-propio/README.md).)

### 4. UTF-8: por qué `texto[0]` no funciona

Los textos de Rust usan la codificación **UTF-8**: cada carácter ocupa entre **1 y 4 bytes**. Las letras sin acento ocupan 1; `ñ`, `á` y `€` ocupan 2 o 3; un emoji, 4.

Por eso, la **longitud en bytes** y el **número de caracteres** no coinciden:

```rust
let palabra = "año";
println!("{} {}", palabra.len(), palabra.chars().count());
```

```text
4 3
```

`.len()` cuenta **bytes** (4: `a`=1, `ñ`=2, `o`=1). `.chars().count()` cuenta **caracteres** (3).

Y por eso Rust **no permite** `texto[0]`: ¿qué devolvería, el primer byte (que puede ser medio carácter) o el primer carácter (que exigiría recorrer el texto)? Para no dar resultados engañosos, simplemente no compila:

```rust
let s = String::from("hola");
let c = s[0];
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
  |     let c = s[0];
  |               ^ string indices are ranges of `usize`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```

La solución es la que propone el compilador: trabajar con **caracteres** mediante `.chars()`:

```rust
for c in "año".chars() {
    print!("[{c}]");
}
println!();
println!("{:?}", "año".chars().nth(1));                    // el carácter en la posición 1
let al_reves: String = "año".chars().rev().collect();       // invertir
println!("{al_reves}");
```

```text
[a][ñ][o]
Some('ñ')
oña
```

### 5. `HashMap`: diccionario clave → valor

Un **`HashMap`** guarda **pares clave → valor**, y permite encontrar un valor muy rápido a partir de su clave. Es como un diccionario: buscas la palabra (la clave) y encuentras su definición (el valor). Ejemplos: stock de cada producto, teléfono de cada contacto, número de veces que aparece cada palabra.

Su tipo es `HashMap<K, V>`: `K` es el tipo de las claves y `V` el de los valores. A diferencia de `Vec`, hay que **importarlo** con `use` antes de usarlo (`use` se explica en la [lección 23](../23-rutas-use/README.md)):

```rust
use std::collections::HashMap;
```

Si lo olvidas:

```text
error[E0433]: cannot find type `HashMap` in this scope
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

**Insertar y leer:**

```rust
let mut stock: HashMap<String, u32> = HashMap::new();
stock.insert(String::from("manzana"), 5);
stock.insert(String::from("pera"), 2);

println!("{:?}", stock.get("manzana"));  // existe
println!("{:?}", stock.get("kiwi"));     // no existe
```

```text
Some(5)
None
```

`.get(clave)` devuelve un `Option`, igual que en `Vec`, porque la clave puede no existir.

**Las claves son únicas.** Insertar una clave que ya existe **sustituye** el valor:

```rust
stock.insert(String::from("manzana"), 7);
println!("{:?}", stock.get("manzana"));
```

```text
Some(7)
```

**Otras operaciones:**

```rust
println!("{}", stock.contains_key("pera"));          // ¿existe la clave?
let kiwis = stock.get("kiwi").copied().unwrap_or(0); // valor o 0 si no existe
if let Some(peras) = stock.get_mut("pera") {         // modificar un valor
    *peras -= 1;
}
let quitado = stock.remove("pera");                  // quitar (devuelve Option)
println!("{}", stock["manzana"]);                    // leer con [] (¡cuidado!)
```

`.copied()` convierte `Some(&5)` en `Some(5)` (de "referencia al número" a "el número"), para poder usar `unwrap_or(0)`.

Igual que en `Vec`, `mapa["clave"]` **detiene el programa** si la clave no existe:

```text
thread 'main' panicked at src/main.rs:2:73:
no entry found for key
```

**Recorrer:**

```rust
for (fruta, cantidad) in &stock {
    println!("{fruta}: {cantidad}");
}
```

**Importante:** un `HashMap` **no guarda ningún orden**. Al recorrerlo, los pares pueden salir en cualquier orden, y puede cambiar de una ejecución a otra. Si necesitas orden, usa `BTreeMap` (sección 7).

### 6. Entry API: insertar o actualizar en un paso

Un caso muy común: **contar** cuántas veces aparece cada palabra. Para cada palabra, si ya está en el mapa, sumas 1; si no, la añades con valor 1. La **Entry API** lo hace en una sola línea:

```rust
use std::collections::HashMap;

let mut conteo: HashMap<String, usize> = HashMap::new();
for palabra in "el gato y el perro y EL pez".split_whitespace() {
    *conteo.entry(palabra.to_lowercase()).or_insert(0) += 1;
}
println!("{} {} {}", conteo["el"], conteo["y"], conteo["gato"]);
```

```text
3 2 1
```

Cómo se lee `*conteo.entry(clave).or_insert(0) += 1`:

1. `conteo.entry(clave)`: busca el hueco de esa clave en el mapa.
2. `.or_insert(0)`: si la clave no existe, la crea con valor `0`. En los dos casos, devuelve una referencia mutable al valor.
3. `*... += 1`: suma 1 al valor al que apunta esa referencia.

Otras variantes: `.or_default()` usa el valor "vacío" del tipo (0 para números, texto vacío, lista vacía), y `.and_modify(|v| ...)` modifica solo si existe.

### 7. Otras colecciones y cuál usar

**`HashSet`**: un conjunto de valores **sin repetir**. Útil para eliminar duplicados o para saber rápido si algo ya ha aparecido.

```rust
use std::collections::HashSet;

let unicos = HashSet::from([1, 2, 2, 3, 3, 3]);
println!("{} {}", unicos.len(), unicos.contains(&2));

let mut visitados = HashSet::new();
println!("{}", visitados.insert("Madrid"));  // true: era nuevo
println!("{}", visitados.insert("Madrid"));  // false: ya estaba
```

```text
3 true
true
false
```

**`BTreeMap`**: como `HashMap`, pero mantiene las claves **ordenadas**.

```rust
use std::collections::BTreeMap;

let mut orden = BTreeMap::new();
orden.insert("pera", 2);
orden.insert("ajo", 1);
orden.insert("mango", 3);
println!("{:?}", orden);
```

```text
{"ajo": 1, "mango": 3, "pera": 2}
```

**`VecDeque`**: una cola en la que se puede **añadir y quitar rápido por los dos extremos**. Útil para colas de tareas (el primero que llega es el primero que sale).

```rust
use std::collections::VecDeque;

let mut cola = VecDeque::from([2, 3]);
cola.push_front(1);   // añadir al principio
cola.push_back(4);    // añadir al final
println!("{:?}", cola);
println!("{:?}", cola.pop_front());  // sacar del principio
```

```text
[1, 2, 3, 4]
Some(1)
```

**Cuál usar:**

| Necesitas... | Usa |
|---|---|
| una lista ordenada por posición | `Vec` (la opción por defecto) |
| buscar valores por una clave | `HashMap` |
| buscar por clave **y** recorrer en orden | `BTreeMap` |
| valores sin repetir / saber si algo ya está | `HashSet` |
| añadir y quitar por los dos extremos | `VecDeque` |

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p colecciones` y compara lo que sale con el código.

| Nivel | Funciones | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `Vec` (crear, `push`, `[i]` vs `.get(i)`, recorrer) y `String` (secciones 2–3) |
| 🟡 Intermedio | `contar_palabras()`, `intermedio()` | `HashMap`, Entry API y bytes vs caracteres (secciones 4–6) |
| 🔴 Avanzado | `agrupar_por_inicial()`, `avanzado()` | `HashSet`, `VecDeque`, `BTreeMap`, `sort`, `dedup`, `retain` y capacidad (secciones 2 y 7) |

**Del código que se explica más adelante:** `[1, 2, 2, 3].into_iter().collect()` convierte un array en otra colección ([lección 31](../31-consumidores-iterador-propio/README.md)). `Vec::with_capacity(1000)` reserva espacio para 1000 elementos de una vez, para que el Vec no tenga que mudarse a un espacio mayor mientras crece (ver "Cómo funciona por dentro").

## Si vienes de JavaScript / NestJS

| JavaScript | Rust |
|---|---|
| `const a = [1, 2]` | `let mut a = vec![1, 2];` |
| `a.push(3)` | `a.push(3)` |
| `a[10]` → `undefined` | `a[10]` → panic; `a.get(10)` → `None` |
| `a.length` | `a.len()` |
| `a.includes(2)` | `a.contains(&2)` |
| `new Map()` / `{}` | `HashMap::new()` |
| `m.get("k")` → `undefined` | `m.get("k")` → `None` |
| `new Set()` | `HashSet::new()` |
| `s.length` (unidades UTF-16) | `s.len()` (bytes) o `s.chars().count()` (caracteres) |

## Errores comunes

| Error | Causa | Solución |
|---|---|---|
| `cannot borrow ... as mutable` al hacer `push` | El Vec o el mapa no es `mut` | `let mut` |
| `expected integer, found &str` en `vec![...]` | Elementos de tipos distintos | Todos del mismo tipo (o un enum, lección 19) |
| Panic `index out of bounds` | `v[i]` con una posición que no existe | `.get(i)` |
| Panic `no entry found for key` | `mapa["clave"]` con una clave que no existe | `.get("clave")` |
| `the type str cannot be indexed by {integer}` | `texto[0]` | `.chars().nth(0)` |
| `cannot find type HashMap in this scope` | Falta importarlo | `use std::collections::HashMap;` |
| El `HashMap` sale "desordenado" | No guarda orden | `BTreeMap` si necesitas orden |

## Cómo funciona Rust por dentro

**Cómo crece un `Vec`.** Un Vec guarda tres datos en el stack: dónde están los elementos en el heap, cuántos hay (`len`) y para cuántos hay espacio reservado (`capacity`). Cuando haces `push` y no cabe, reserva un espacio aproximadamente del doble, copia los elementos allí y libera el antiguo. Por eso añadir es rápido casi siempre, y por eso `with_capacity` ayuda si conoces el tamaño. Esta "mudanza" es también la razón del error de la [lección 17](../17-borrowing/README.md): no puedes guardar una referencia a un elemento y hacer `push` a la vez.

**Por qué `HashMap` es rápido.** Convierte cada clave en un número (su *hash*) que indica directamente en qué posición buscar, en lugar de recorrer todos los pares. Por defecto usa un algoritmo resistente a ataques en los que alguien envía claves elegidas para que todas caigan en la misma posición y el mapa se vuelva lento.

**`String` es un `Vec` de bytes con una garantía.** Por dentro, un `String` es un `Vec<u8>` (una lista de bytes) con la garantía de que siempre contiene UTF-8 válido. Por eso tiene `len`, `capacity` y `push`, igual que un Vec.

## Resumen

- **`Vec<T>`**: lista que crece. `push`, `pop`, `insert`, `remove`, `len`, `contains`, `sort`, `retain`. `v[i]` detiene el programa si no existe; `v.get(i)` devuelve `Option`.
- Recorrer con `&v` (leer), `&mut v` (modificar) o `v` (consumir).
- **`String`**: crear con `String::from`, `to_string` o `format!`; unir con `push_str` o `format!`; métodos `trim`, `to_uppercase`, `contains`, `replace`, `split`.
- Los textos son **UTF-8**: `len()` cuenta bytes, `chars().count()` cuenta caracteres, y `texto[0]` no existe.
- **`HashMap<K, V>`**: clave → valor, claves únicas, sin orden. `insert`, `get` (devuelve `Option`), `contains_key`, `remove`.
- **Entry API**: `*mapa.entry(k).or_insert(0) += 1` para contar.
- **`HashSet`** (sin repetidos), **`BTreeMap`** (ordenado) y **`VecDeque`** (cola por los dos extremos).

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Vec](../../glosario/20-colecciones/vec.md) · [HashMap](../../glosario/20-colecciones/hashmap.md) · [UTF-8](../../glosario/20-colecciones/utf-8.md) · [Entry API](../../glosario/20-colecciones/entry-api.md) · [Iterador](../../glosario/20-colecciones/iterador.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 19 · Enums, Option y match](../19-enums/README.md) · [Índice](../../README.md#hoja-de-ruta) · [21 · Manejo de errores →](../21-errores/README.md)
<!-- /nav -->
