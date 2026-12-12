# Scheduler

> Lección [48 · Scheduler (tareas programadas)](../../loco/lecciones/48-scheduler.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **scheduler** (planificador) es un programa que **ejecuta comandos según un horario**: "esto cada lunes a las 9", "esto cada minuto". En Loco, los trabajos se describen en `config/scheduler.yaml` (qué ejecutar con `run`, cuándo con `schedule`) y se arranca con `cargo loco scheduler --config config/scheduler.yaml`. Es un proceso aparte del servidor web.

## Ejemplos

```yaml
# config/scheduler.yaml
jobs:
  limpiar_peces:
    run: "limpiar_mascotas especie:pez"   # ejecuta una task de Loco
    schedule: "0 0 3 * * * *"             # todos los días a las 3:00 UTC
  ping:
    run: "echo ping"
    shell: true
    schedule: every 1 minute
```

```bash
cargo loco scheduler --config config/scheduler.yaml
```

## Para profundizar

Un scheduler (planificador) ejecuta trabajos de forma recurrente según una especificación temporal (expresión cron o intervalo). Sirve para tareas de mantenimiento, sincronizaciones, informes periódicos o expiración de datos.

- **En Loco**: se configura en YAML (`config/scheduler.yaml` o la sección `scheduler` del entorno); cada job define `run` (una task de Loco o un comando de shell con `shell: true`), `schedule` y `tags`. Se ejecuta con `cargo loco scheduler`, como proceso independiente.
- **Ejecuciones duplicadas**: si hay varias réplicas del scheduler, cada job se ejecuta una vez por réplica. Debe haber una sola instancia o usar un bloqueo distribuido.
- **Solapamiento**: si un job tarda más que su intervalo, pueden coincidir dos ejecuciones. Las tareas deben ser idempotentes o comprobar si ya hay una en curso.
- **Diseño**: el job programado debe ser ligero y, si el trabajo es pesado, encolar jobs para los workers.
