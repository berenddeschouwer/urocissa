embed files with:
  cargo build --release --features embed-frontend


cross-compile
  cd uricossa # git repo
  #
  #  Make pi-rust-builder, a container to cross compile
  #
  podman build -t pi-rust-builder - <<-EOF
      FROM ghcr.io/cross-rs/aarch64-unknown-linux-gnu:main
      ENV RUSTUP_HOME=/usr/local/rustup \
          CARGO_HOME=/usr/local/cargo \
          PATH=/usr/local/cargo/bin:$PATH
      RUN curl \
              --proto '=https' --tlsv1.2 \
              -sSf https://sh.rustup.rs \
          | sh \
              -s -- \
              -y \
              --default-toolchain stable \
              --profile minimal \
              --target aarch64-unknown-linux-gnu
EOF
  #
  #  Cross-compile, and copy the binary back out
  #
  podman run \
      --rm \
      -v "$PWD":/project:Z -v ~/.cargo/registry:/cargo/registry:Z \
      -w /project pi-rust-builder \
      sh -c \
          "cd gallery-backend; \
           cargo build --release --target aarch64-unknown-linux-gnu --features embed-frontend"
  #
  #  Binary is at:
  #
  gallery-backend/target/aarch64-unknown-linux-gnu/release/urocissa
