# Flappy Rust

Um jogo estilo Flappy Bird feito em **Rust** com [macroquad](https://github.com/not-fl3/macroquad), com uma única base de código para **Linux, WebAssembly/Web e Android**.

## Recursos

- Gameplay clássico de toque/clique ou tecla **Espaço**.
- Física simples, obstáculos procedurais e pontuação com melhor resultado na sessão.
- Janela redimensionável no desktop e canvas responsivo na Web.
- Código compartilhado entre Linux, Web e Android.
- GitHub Actions pronto para gerar artefatos dos três alvos.

## Rodar no Linux

Instale o Rust pelo [rustup](https://rustup.rs/) e execute:

```bash
cargo run --release
```

Controles: clique, Espaço ou Enter para voar; `R` reinicia.

## Rodar na Web

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
./scripts/build-web.sh
python3 -m http.server 8080 --directory web
```

Abra `http://localhost:8080`. Para deploy, publique a pasta `web/` em qualquer host de arquivos estáticos.

## Gerar Android

Pré-requisitos: Android SDK/NDK configurados e `cargo-apk`:

```bash
cargo install cargo-apk
cargo apk build --release
```

O APK será gerado em `target/release/apk/`. O workflow do GitHub Actions configura SDK, build tools e gera o APK automaticamente.

## Build de todos os alvos

O arquivo `.github/workflows/build.yml` executa builds de Linux, WebAssembly e Android em cada push ou pull request. Os resultados ficam disponíveis como artefatos da execução.

## Licença

MIT.
