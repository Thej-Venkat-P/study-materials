# Command-line tools for the security labs. Runs as a normal user and without extra privileges.
FROM debian:stable-slim
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      ca-certificates curl dnsutils file binutils john netcat-openbsd nmap openssl tshark xxd \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --create-home student
ENV PATH="/usr/sbin:/usr/bin:/sbin:/bin"
USER student
WORKDIR /home/student
