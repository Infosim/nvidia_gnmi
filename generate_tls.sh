#!/usr/bin/env bash

# create directory for tls key
mkdir -p tls

# generate a (private) server key
openssl genrsa -out tls/server.key 2048

# create certificate signing request (CSR)
openssl req -new -key tls/server.key -out tls/server.csr -subj "/C=DE/ST=Bavaria/L=Wuerzburg/O=Infosim GmbH & Co. KG/CN=research.infosim.net"

# self sign the CSR to create a certificate
openssl x509 -req -days 365 -in tls/server.csr -signkey tls/server.key -out tls/server.pem
