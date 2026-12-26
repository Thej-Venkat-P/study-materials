# Compiler and debugger for the reverse-engineering lesson. Runs as a normal user and without extra privileges.
FROM debian:stable-slim
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      binutils file gcc gdb libc6-dev make python3 xxd \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --create-home student
USER student
WORKDIR /home/student
