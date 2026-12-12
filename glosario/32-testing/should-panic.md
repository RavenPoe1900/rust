# `#[should_panic]`

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`#[should_panic]` se pone encima de un test para decir "**este test pasa si hay panic**". Sirve para comprobar que una función se detiene cuando debe:

```rust
#[test]
#[should_panic(expected = "división por cero")]
fn dividir_entre_cero() {
    dividir(10, 0);
}
```

Con `expected = "..."`, además exige que el mensaje del panic contenga ese texto, para que el test no pase por un panic distinto. Si la función no hace panic, el test falla con `test did not panic as expected`.

Para funciones que devuelven `Result` no hace falta: basta con `assert!(f().is_err())`.

## Ejemplos

```rust
fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 { panic!("división por cero"); }
    a / b
}

#[test]
#[should_panic(expected = "división por cero")]
fn dividir_por_cero_falla() {
    dividir(1, 0);
}
```

## Para profundizar

`#[should_panic]` invierte el criterio de éxito de un test: pasa solo si el cuerpo provoca un panic. Con `expected = "texto"` exige además que el mensaje del panic **contenga** ese texto.

- **Uso**: verificar que una función rechaza entradas que violan sus precondiciones (índices inválidos, invariantes rotas).
- **Riesgo**: sin `expected`, un panic por cualquier otra causa (un `unwrap` en la preparación del test) hace que el test pase por error.
- **Alternativa para errores recuperables**: si la función devuelve `Result`, es mejor comprobar el error de forma explícita: `assert!(matches!(r, Err(MiError::Invalido)))`.
