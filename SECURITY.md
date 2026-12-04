# Política de Seguridad

## Versiones Soportadas

| Versión | Soporte          |
| ------- | ---------------- |
| 1.0.x   | ✅ Soporte activo |
| < 1.0   | ❌ Solo críticos  |

## Reportar Vulnerabilidades

Si encuentras una vulnerabilidad de seguridad, **NO abras un issue público**.

Envía un reporte privado a: **security@mks-ultimate-webos.dev**

Incluye:
- Descripción del problema e impacto
- Pasos para reproducir
- Versión afectada (MKS Ultimate WebOS vX.Y.Z)
- Entorno (OS, arquitectura, kernel)
- PoC o capturas si aplica

**Tiempo de respuesta:** < 72 horas con acuse de recibo.

## Divulgación Responsable

- Confirmamos la recepción en 72h
- Coordinamos un fix con el reporte
- Publicamos un advisory (CVE si aplica) + credit al researcher
- Timeline de disclosure de 90 días desde el reporte

## Alcance

Reportes válidos incluyen:
- Ejecución remota de código
- Escalada de privilegios
- Bypass de permisos Tauri/CSP
- Fuga de credenciales SSH/llaves privadas
- Inyección de comandos en el terminal PTY
- Escalada en túneles SSH

Fuera de alcance:
- Vulnerabilidades en dependencias sin exploit directo
- Denegación de servicio local trivial
- Falta de sanitización en UI sin impacto de seguridad
