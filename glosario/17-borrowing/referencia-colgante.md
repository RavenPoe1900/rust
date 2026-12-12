# Referencia colgante

> Lección [17 · Referencias y borrowing](../../samples/17-borrowing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **referencia colgante** (*dangling*) es una referencia que apunta a un valor que **ya se ha liberado**, como tener la dirección de una casa que ya han derribado. Usarla da resultados impredecibles y es un fallo de seguridad grave en lenguajes como C.

En Rust **no puede existir**: el compilador comprueba que todo valor viva al menos tanto como las referencias que apuntan a él. El caso típico que rechaza es devolver una referencia a una variable local de la función; la solución es devolver el valor (por ejemplo, `String`) en lugar de la referencia.

## Ejemplos

```rust
fn colgante() -> &String {   // ERROR: missing lifetime specifier
    let s = String::from("hola");
    &s                        // s se libera al salir... la referencia no apuntaría a nada
}

fn correcta() -> String {     // solución: devolver el valor, no una referencia
    String::from("hola")
}
```

## Para profundizar

Una referencia colgante (*dangling reference*) apunta a memoria que ya ha sido liberada o reutilizada. Acceder a ella es comportamiento indefinido en C/C++ y origen de muchas vulnerabilidades (*use-after-free*).

- **Cómo lo impide Rust**: el *borrow checker* exige que el *lifetime* de toda referencia esté contenido en la vida del valor referenciado. Si no puede demostrarlo, no compila (`E0106`, `E0515`, `E0597`).
- **Casos clásicos rechazados**: devolver una referencia a una variable local, guardar en un struct una referencia que vive menos que el struct, o conservar una referencia a un elemento de un `Vec` y después hacer `push` (que puede reubicar el buffer).
- **Soluciones**: devolver valores propios (`String`, `Vec`), usar índices o claves en lugar de referencias, o pasar a propiedad compartida (`Rc`/`Arc`).
