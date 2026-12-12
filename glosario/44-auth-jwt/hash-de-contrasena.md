# Hash de contraseña

> Lección [44 · Autenticación con JWT](../../loco/lecciones/44-auth-jwt.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **hash de contraseña** es el resultado de pasar la contraseña por una función de **un solo sentido**: desde la contraseña se calcula el hash, pero desde el hash no se puede recuperar la contraseña. La base de datos guarda solo el hash; para comprobar un login se compara con lo que escribe el usuario. Loco usa **Argon2**, lento a propósito, con una **sal** aleatoria: la misma contraseña da hashes distintos cada vez.

## Ejemplos

```text
"secreto123"  →  $argon2id$v=19$m=19456,t=2,p=1$c2FsdA$Zk3...   (lo que se guarda)
```

```rust
let hash = hash::hash_password("secreto123")?;
assert!(hash::verify_password("secreto123", &hash));
```

## Para profundizar

El *hashing* de contraseñas aplica una función de derivación de claves **lenta, con sal y deliberadamente costosa** para almacenar un verificador en lugar de la contraseña. Al iniciar sesión se repite el cálculo y se comparan los resultados.

- **Algoritmos adecuados**: **Argon2id** (recomendado por OWASP, el que usa Loco), scrypt y bcrypt. Requieren mucha memoria o CPU, lo que encarece los ataques por fuerza bruta con GPU.
- **Inadecuados**: MD5, SHA-1 y SHA-256 sin más. Son hashes rápidos, pensados para integridad, que permiten miles de millones de intentos por segundo.
- **Sal**: valor aleatorio por usuario, almacenado junto al hash (formato PHC: `$argon2id$v=19$m=...,t=...,p=...$sal$hash`). Impide las tablas precalculadas y que dos contraseñas iguales produzcan el mismo hash.
- **Parámetros**: se ajustan al hardware (memoria, iteraciones, paralelismo). El formato PHC permite subirlos con el tiempo y volver a calcular el hash en el siguiente login.
