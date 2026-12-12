# 48 · Scheduler (tareas programadas)

> Código de la lección: [tienda/config/scheduler.yaml](../tienda/config/scheduler.yaml)
> Probar: `cargo loco scheduler --config config/scheduler.yaml --list`

<!-- nav -->
[← 47 · Workers y colas](47-workers.md) · [Índice](../../README.md#hoja-de-ruta) · [49 · Tasks de CLI →](49-tasks.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **scheduler** (planificador) y para qué sirve;
- cómo se describen los trabajos en **`scheduler.yaml`**: `run`, `shell`, `schedule`, `tags`, `output`;
- las dos formas de escribir el horario: **en inglés** (`every 1 minute`) y **cron** (`0 0 9 * * Mon *`);
- qué es **UTC** y por qué los horarios cron van en UTC;
- cómo **listar**, **probar** y **arrancar** el scheduler;
- qué pasa cuando un trabajo programado **falla**.

Las tasks que ejecuta el scheduler se explican en la lección [49](49-tasks.md); basta saber que son comandos como `cargo loco task limpiar_mascotas especie:pez`.

---

## Conceptos desde cero

### 1. Hacer cosas a una hora fija

Hay trabajos que nadie pide pero hay que hacer **periódicamente**:

- borrar datos de prueba cada lunes;
- enviar un informe de stock cada mañana a las 8;
- comprobar cada minuto que un servicio responde.

Un **scheduler** (planificador) es un programa que **ejecuta comandos según un horario**. Tú le dices "esto, cada lunes a las 9", y él lo lanza solo.

**Analogía:** la alarma del móvil. Configuras una vez la hora y los días, y suena sola cada vez.

| | Worker (lección 47) | Scheduler |
|---|---|---|
| Cuándo se ejecuta | cuando el código lo pide (`perform_later`) | **a una hora** o **cada cierto tiempo** |
| Lo dispara | una acción (un usuario pidió un informe) | el reloj |

### 2. `scheduler.yaml`: la lista de trabajos

Se genera con `cargo loco generate scheduler`. [`config/scheduler.yaml`](../tienda/config/scheduler.yaml):

```yaml
output: stdout
jobs:
  # Ejecuta una task de Loco
  limpiar_peces_lunes:
    run: "limpiar_mascotas especie:pez dry:si"
    schedule: "0 0 9 * * Mon *"     # lunes 09:00 UTC
    tags: ["mantenimiento"]

  # Ejecuta un comando de shell
  latido:
    shell: true
    run: "echo tienda viva"
    schedule: every 1 minute
    output: silent
    tags: ["infra"]
```

Cada trabajo tiene un **nombre** (`limpiar_peces_lunes`, `latido`) y estas opciones:

| Opción | Qué indica |
|---|---|
| **`run`** | qué ejecutar |
| **`shell`** | `true`: `run` es un **comando de terminal** (como `echo` o un script). Si no se pone: `run` es una **task de Loco** con sus argumentos |
| **`schedule`** | **cuándo**: en inglés o en formato cron (secciones 3 y 4) |
| `tags` | etiquetas para arrancar solo un grupo de trabajos |
| `output` | `stdout`: mostrar lo que imprime el trabajo; `silent`: ocultarlo. La de arriba del todo es la opción por defecto |
| `run_on_start` | `true`: ejecutarlo también nada más arrancar el scheduler |

### 3. Horarios en inglés

La forma más legible:

| `schedule` | Significa |
|---|---|
| `every 5 seconds` | cada 5 segundos |
| `every 1 minute` | cada minuto |
| `every 2 hours` | cada 2 horas |
| `every day at 10:00 am` | todos los días a las 10:00 |

### 4. Horarios cron

Para horarios más precisos ("los lunes a las 9") se usa el formato **cron**: una línea con campos separados por espacios, cada uno para una unidad de tiempo. Loco usa **7 campos** (el último, el año, se puede omitir y dejar 6):

```text
 0    0    9    *     *     Mon   *
 │    │    │    │     │     │     └── año          (* = todos)
 │    │    │    │     │     └──────── día semana   (Mon, Tue... o 0-6)
 │    │    │    │     └────────────── mes          (1-12)
 │    │    │    └──────────────────── día del mes  (1-31)
 │    │    └───────────────────────── hora         (0-23)
 │    └────────────────────────────── minuto       (0-59)
 └─────────────────────────────────── segundo      (0-59)
```

"En el segundo 0, minuto 0, hora 9, cualquier día del mes, cualquier mes, los lunes, cualquier año" = **los lunes a las 9:00:00**.

| Símbolo | Significa | Ejemplo | Lectura |
|---|---|---|---|
| `*` | cualquiera | `0 * * * * * *` | cada minuto, en el segundo 0 |
| número | exactamente ese | `0 30 8 * * * *` | todos los días a las 8:30 |
| `*/n` | cada n | `*/5 * * * * * *` | cada 5 segundos |
| `a-b` | de a a b | `0 0 9 * * Mon-Fri *` | de lunes a viernes a las 9 |
| `a,b` | a y b | `0 0 8,20 * * * *` | a las 8 y a las 20 |

**Cuidado:** muchos ejemplos de cron en internet tienen **5 campos** (sin segundos ni año). En Loco no funcionan: añade el segundo delante (y, si quieres, el año detrás).

```text
$ cargo loco scheduler --config prueba.yaml      # con schedule: "0 9 * * 1"
Error: Scheduler(InvalidCronSyntax { cron: "0 9 * * 1", error: "expected 6 or 7 fields, found 5" })
```

### 5. UTC: la hora de referencia

Los horarios cron se interpretan en **UTC** (*Tiempo Universal Coordinado*): la hora de referencia mundial, sin zonas horarias ni cambios de verano. Cada país tiene un desfase respecto a UTC: Colombia y Perú, UTC−5; España, UTC+1 en invierno y UTC+2 en verano.

En la prueba de la sección 6, el log (en UTC) marca `17:33:55` y el comando `date` (hora local, UTC−5) imprime `12:33:55`. **Es el mismo instante.**

Por eso `"0 0 9 * * Mon *"` se ejecuta a las 9:00 **UTC**, que en Colombia son las **4:00**. Si quieres que sea a las 9:00 en Colombia, suma 5 horas: `"0 0 14 * * Mon *"`.

Los servidores suelen trabajar en UTC precisamente para evitar líos con zonas horarias y cambios de hora.

### 6. Listar, probar y arrancar

**Listar** los trabajos configurados:

```text
$ cargo loco scheduler --config config/scheduler.yaml --list
#      job_name            run_on_start  schedule          tags           run
1      latido              false         every 1 minute    infra          "echo tienda viva"
2      limpiar_peces_lunes false         0 0 9 * * Mon *   mantenimiento  "limpiar_mascotas especie:pez dry:si"
```

**Sin `--config`**, Loco busca los trabajos dentro de la configuración del entorno (`config/development.yaml`, clave `scheduler:`), que en este proyecto no existe:

```text
$ cargo loco scheduler --list
Error: Scheduler(Empty)
```

**Arrancar** el scheduler: se queda funcionando y lanza cada trabajo a su hora, hasta que lo pares con Ctrl+C.

```bash
cargo loco scheduler --config config/scheduler.yaml                       # todos
cargo loco scheduler --config config/scheduler.yaml --name latido         # solo uno
cargo loco scheduler --config config/scheduler.yaml --tag mantenimiento   # solo un grupo
```

**Para probar** sin esperar al lunes, un archivo con horarios cortos (cada 5 segundos), incluido uno que falla a propósito:

```yaml
output: stdout
jobs:
  latido:
    shell: true
    run: "echo tienda viva; date +%T"
    schedule: every 5 seconds
  limpiar:
    run: "limpiar_mascotas especie:pez dry:si"
    schedule: "*/5 * * * * * *"
    run_on_start: true
  roto:
    shell: true
    run: "exit 3"
    schedule: every 5 seconds
```

La salida real (resumida):

```text
17:33:51  INFO execute job command command=".../tienda-cli task" job_name="limpiar"
se borrarían 1 mascota(s) de especie 'pez'
17:33:51 DEBUG execute scheduler job finished duration=18.56ms status_code=0 job_name="limpiar"

17:33:55  INFO execute job command command="exit 3" job_name="roto"
17:33:55  INFO execute job command command="echo tienda viva; date +%T" job_name="latido"
tienda viva
17:33:55 ERROR failed to execute scheduler job in sub process duration=4.43ms status_code=3 job_name="roto"
12:33:55
17:33:55 DEBUG execute scheduler job finished duration=5.97ms status_code=0 job_name="latido"
...
17:34:00  INFO execute job command ... job_name="latido"
```

Qué se ve:
- `limpiar` se ejecuta **al arrancar** (`17:33:51`, por `run_on_start`) y después cada 5 segundos.
- Para una task, el scheduler lanza **el propio programa** de la app (`tienda-cli task ...`), como si escribieras `cargo loco task` en la terminal.
- `status_code=0` significa que terminó bien; `roto` termina con código **3** y se registra un **ERROR**, pero **los demás trabajos siguen** funcionando y `roto` se vuelve a intentar en su siguiente turno.

### 7. Un proceso aparte

El scheduler **no se ejecuta dentro del servidor web**: es otro proceso (`cargo loco scheduler`, o junto al servidor con `cargo loco start --all`). Y cada ejecución de un trabajo es, a su vez, un **subproceso** nuevo.

Ventaja: si un trabajo se cuelga o falla (como `roto`), no afecta al servidor ni a los demás trabajos. Inconveniente: en producción hay que acordarse de **arrancar** el scheduler, y **solo uno**: si arrancas dos, cada trabajo se ejecutará dos veces.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer [scheduler.yaml](../tienda/config/scheduler.yaml) y lanzar `--list` | Los trabajos y sus opciones (secciones 2 y 6) |
| 🟡 Intermedio | Arrancar con `--name latido` (cambiando `output: silent` por `stdout`) y verlo cada minuto | Trabajos de shell y horario en inglés (sección 3) |
| 🔴 Avanzado | Escribir el horario cron de "de lunes a viernes a las 8:00 en tu hora local" y comprobarlo con un archivo de prueba | Cron de 7 campos y UTC (secciones 4 y 5) |

**Del código, lo que no se ha explicado arriba:**
- `limpiar_peces_lunes` ejecuta la task con `dry:si`: solo informa, no borra. Para que borre de verdad, quita el `dry:si`.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `@nestjs/schedule` + `@Cron('0 9 * * 1')` | un trabajo en `scheduler.yaml` con `schedule: "0 0 9 * * Mon *"` |
| `@Interval(60000)` | `schedule: every 1 minute` |
| se ejecuta **dentro** del proceso de Nest | proceso **aparte**; cada ejecución, un subproceso |
| `CronExpression.EVERY_DAY_AT_10AM` | `schedule: every day at 10:00 am` |
| cron de 5 o 6 campos | cron de **7** campos, en **UTC** |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `Error: Scheduler(Empty)` | Sin `--config`, busca `scheduler:` en `config/development.yaml` | `--config config/scheduler.yaml` |
| El trabajo se ejecuta horas antes o después | El cron va en **UTC** | Sumar o restar tu desfase |
| `InvalidCronSyntax ... expected 6 or 7 fields, found 5` | Cron de 5 campos | Añadir el segundo delante (y el año detrás) |
| `Error: Scheduler(TaskNotFound("x"))` al arrancar | `run` no es una task registrada, o falta `shell: true` para un comando de terminal | Registrar la task (lección 49) o poner `shell: true` |
| No se ve lo que imprime el trabajo | `output: silent` | `output: stdout` |
| Cada trabajo se ejecuta dos veces | Hay dos schedulers arrancados | Arrancar solo uno |
| Los trabajos nunca se ejecutan en producción | No se arrancó el scheduler | `cargo loco scheduler ...` o `cargo loco start --all` |

## Cómo funciona por dentro

**Un bucle con un reloj.** Al arrancar, el scheduler lee el YAML, calcula para cada trabajo **cuándo toca la próxima vez** y espera. Cuando llega la hora, lanza el trabajo y calcula la siguiente.

**Cada ejecución es un subproceso.** Con `shell: true`, ejecuta `run` con la shell del sistema (`/bin/sh -c "..."`). Sin `shell`, ejecuta el binario de la app con `task` y los argumentos. El código de salida del subproceso (`status_code`) dice si salió bien (0) o mal (otro número).

**Sin memoria.** El scheduler no recuerda ejecuciones pasadas. Si estaba parado a la hora de un trabajo, esa ejecución no se recupera.

## Resumen

- Un **scheduler** ejecuta comandos según un horario. En Loco, los trabajos se escriben en **`scheduler.yaml`**.
- Cada trabajo: **`run`** (qué), **`schedule`** (cuándo), `shell: true` si es un comando de terminal (si no, es una task), `tags`, `output`, `run_on_start`.
- Horario en inglés (`every 1 minute`) o **cron de 7 campos** (`seg min hora día mes día-semana año`; el año es opcional), interpretado en **UTC**.
- `--list` para ver, `--name` / `--tag` para arrancar solo algunos; sin `--config` da `Scheduler(Empty)`.
- Es un **proceso aparte**: un trabajo que falla no afecta a los demás ni al servidor. Arranca **uno solo**.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Scheduler](../../glosario/48-scheduler/scheduler.md) · [Cron](../../glosario/48-scheduler/cron.md) · [UTC](../../glosario/48-scheduler/utc.md) · [Task (tarea de CLI)](../../glosario/48-scheduler/task-tarea-de-cli.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 47 · Workers y colas](47-workers.md) · [Índice](../../README.md#hoja-de-ruta) · [49 · Tasks de CLI →](49-tasks.md)
<!-- /nav -->
