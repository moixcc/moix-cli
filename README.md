# Cliente MOIX

## Objetivos

1. Crear una aplicación muy pequeña que permita generar y publicar en nuestra [plataforma MOIX](https://www.moix.cc).
2. Ser multiplataforma y con el mínimo de dependencias en su ejecución.
3. Priorizar el uso mínimo de recursos de los dispositivos y con una capa de seguridad.

## Etapas de desarrollo

### Sol: Etapa experimental

```bash
cargo install moix-cli --git https:// --target dev
```

> No se recomienda su uso para el desarrollo o documentación por ser propenso a multiples cambios.

### Lua: Etapa de prueba

```bash
cargo install moix-cli --git https://
```

> Se tiene máximo 30 días para pruebas en busca de errores u otros.

### Pacha: Etapa en producción

```bash
cargo install --locked moix-cli
```

> La versión más estable y lista para usar en producción.
