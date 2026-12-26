Native desktop app and usr interface.

## Dependency rules

- client-core & matrix-service must be independted of UI.
- desktop cordinates app components.
- circular deps are prohibited.

## Secuirty 

russy delegates matrix cryptographic operations to the offical matrix rust sdk.

custom cryptographic implementations are outside the scope of the project.

## status 

architecture is provisional & will evolve through documented architectural decisions.
