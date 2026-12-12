# Concurrencia vs paralelismo

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son dos ideas parecidas pero distintas:

- **Concurrencia**: tener **varias tareas en marcha** a la vez, aunque se turnen. Un cocinero que alterna entre dos ollas.
- **Paralelismo**: ejecutar tareas **literalmente al mismo tiempo**, en núcleos distintos de la CPU. Dos cocineros, cada uno con su olla.

Los **hilos** (lección 36) dan paralelismo real. **async** (lección 37) da sobre todo concurrencia: muchas tareas que se turnan mientras esperan (la red, un archivo, la base de datos), con pocos hilos. Un servidor web necesita las dos: Tokio reparte miles de tareas async entre unos pocos hilos.

## Ejemplos

```text
Concurrencia (1 núcleo):  A──B──A──C──B──A
Paralelismo (3 núcleos):  A──────
                          B──────
                          C──────
```

## Para profundizar

Son dos conceptos relacionados pero distintos:

- **Concurrencia**: propiedad de la **estructura** del programa: varias tareas progresan de forma intercalada y pueden estar en curso a la vez. Se trata de componer y coordinar trabajo independiente.
- **Paralelismo**: propiedad de la **ejecución**: varias operaciones se ejecutan literalmente al mismo tiempo en varios núcleos.

- **En Rust**: los hilos (`std::thread`, `rayon`) dan paralelismo, adecuado para trabajo intensivo de **CPU**. Async (`tokio`) da concurrencia eficiente para trabajo intensivo de **E/S** (miles de conexiones con pocos hilos); el runtime *multi-thread* de tokio añade paralelismo repartiendo tareas entre núcleos.
- **Regla práctica**: servidor web o cliente de red → async; cálculo, compresión o procesado de imágenes → `rayon` o hilos (o `spawn_blocking` dentro de tokio).
