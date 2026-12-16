# Renzu Grid

Renzu Grid is an open-source, modular framework for distributed media processing, initially focused on event photography.

It provides a unified environment where photographers, editors, retouchers, and automated processing services can work with shared digital assets through configurable workflows.

Renzu Grid is designed to operate on a single computer or scale to a distributed cluster. Input sources, storage providers, processing workers, and output destinations are interchangeable modules.

## Key principles

- Modular and extensible architecture
- Configurable processing workflows
- Pluggable input and output adapters
- Storage-agnostic architecture
- Human and automated processing
- Asset versioning and processing history
- API-first and headless design
- Standalone and distributed deployment
- Offline operation without cloud dependencies
- No vendor lock-in

## Initial focus

The initial focus is event photography, covering the entire workflow from image ingestion and selection to processing, review, and delivery.

## Future development

Future development will extend Renzu Grid to video processing, short-form video production, and other digital media workflows.

## Architecture proposal

The Rust library defines the data model and component contracts for review. It has no running server, storage backend, worker, or user interface. Workflow validation and route evaluation are placeholders.

Read the [architecture and open questions](docs/architecture.md) for the deployment model, a RAW-to-JPEG walkthrough, failure handling, and examples of parallel work and multi-asset output.

Run `cargo check --offline --all-targets` to check the library and `cargo test --offline --doc` to compile the design examples. Use `cargo doc --offline --no-deps` to browse the contracts locally.

## License

Renzu Grid is licensed under the [MIT License](LICENSE).
