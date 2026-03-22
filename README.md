Documentación del Programa: Validador de Tickets QR en Solana (Anchor)

Este repositorio contiene la implementación de un contrato inteligente (Smart Contract) desarrollado bajo el framework Anchor para la red de Solana. El objetivo primordial del programa es la gestión descentralizada de eventos y la validación de acceso mediante identificadores únicos.

1. Descripción General

El sistema permite la creación de configuraciones de eventos y el registro de validación de tickets. Utiliza el modelo de Cuentas Derivadas del Programa (PDA) para garantizar la integridad de los datos y la propiedad de los recursos, asegurando que cada ticket sea validado una única vez y solo por la autoridad competente.

2. Lógica de Negocio y Funciones

2.1. initialize_event (Inicialización de Evento)

Establece las bases de un evento en la blockchain.

Parámetros: Identificador único del evento (event_id) y costo de entrada (price).

Seguridad: Define a la cuenta firmante como la única autoridad autorizada para realizar modificaciones posteriores.

Persistencia: Crea una cuenta de estado (EventConfig) para almacenar metadatos críticos.

2.2. validate_ticket (Validación de Acceso)

Ejecuta la lógica de comprobación para el ingreso a un evento.

Parámetros: Identificador del ticket (ticket_id) y el event_id correspondiente.

Flujo de Validación:

Verificación del estado activo del evento.

Autenticación de la firma de la autoridad.

Comprobación de estado previo: Si el ticket ya fue procesado, el programa revierte la transacción.

Efectos: Registra el estado is_used y almacena la marca de tiempo (Unix Timestamp) de la validación.

2.3. update_price (Actualización de Costos)

Permite la modificación dinámica del precio del evento.

Parámetros: event_id y el nuevo valor en lamports (new_price).

Seguridad: Restringido exclusivamente mediante restricciones de firma a la autoridad original del evento.

3. Arquitectura de Datos (PDAs)

El programa implementa una jerarquía de cuentas basada en semillas (seeds) para evitar colisiones y facilitar la localización de datos:

CuentaSemillas (Seeds)PropósitoEventConfig["event", authority, event_id]Almacenar configuración y estado del evento.TicketLog["ticket", event_pda, ticket_id]Registrar el historial de uso de un ticket específico.4. Gestión de Excepciones y Seguridad

El programa integra un módulo de errores personalizados para el manejo de estados inválidos:

TicketAlreadyUsed: Se activa si se intenta validar un ticket cuyo estado is_used ya es verdadero.

EventNotActive: Se activa si el campo is_active de la configuración es falso.

Unauthorized: Restricción de acceso para cuentas que no coinciden con la autoridad registrada.

5. Requerimientos del Entorno

Lenguaje: Rust.

Framework: Anchor (0.28.0 o superior).

Red: Compatible con Solana Devnet y Mainnet.
