FROM golang:1.16-alpine

ADD . ./../ascii-art-web
WORKDIR /ascii-art-web

EXPOSE 8080
VOLUME /ascii-art-web

CMD go run . 