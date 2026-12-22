# MOIX

## Objetivos

1. Crear una aplicación optimizada para desplegar en nuestra [plataforma MOIX](https://www.moix.cc).
2. Ser multiplataforma y con el mínimo de dependencias.
3. Priorizar el uso mínimo de recursos y con una capa de seguridad.

## Ruta de desarrollo

- [ ] Client - Ejecución y herramientas en local
  - [ ] b64: Convertir archivos a base 64 (.txt)

- [ ] Funtor - Plataforma MOIX para IoT
  - [ ] cdn: Publicar en servidor remoto archivos estáticos.

- [ ] Nobit - Base de datos contable
  - [ ] Aplicar metodologías contables para la administración de datos.

## Etapas de desarrollo

### Sol: Etapa experimental

```bash
cargo install --git https://github.com/moixcc/moix-cli.git --branch dev
```

> No se recomienda su uso para el desarrollo o documentación por ser propenso a multiples cambios.

### Lua: Etapa de prueba

```bash
cargo install --git https://github.com/moixcc/moix-cli.git
```

> Se tiene máximo 30 días para pruebas en busca de errores u otros.

### Pacha: Etapa en producción

```bash
cargo install --locked moix-cli
```

> La versión más estable y lista para usar en producción.

## Referencias
