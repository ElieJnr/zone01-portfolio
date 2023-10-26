# Groupie-Tracker

## Authors 
[muciss](https://learn.zone01dakar.sn/git/muciss)

[emalo](https://learn.zone01dakar.sn/git/emalo)

[edieng](https://learn.zone01dakar.sn/git/edieng)

## Description

Groupie Trackers consists on receiving a given API and manipulate the data contained in it, in order to create a site, displaying the information.
 

## Usage

### Run it with Docker

```bash
git clone https://learn.zone01dakar.sn/git/emalo/groupie-tracker

cd groupie-tracker

docker image build -f Dockerfile -t <name_of_the_image> .

docker container run -p <port_you_what_to_run> --detach --name <name_of_the_container> <name_of_the_image>
```

### Run it in the Terminal Directly

```bash
go run .
```

## Depedencies

`bufio`\
`log`\
`fmt`\
`net/http`\
`io`\
`strings` \
`strconv` \
`html/template`\
`encoding/json`

## Structure
 `main.go` : Entry point of the application\
 `internals/` : Contains \
    --> `handlers/`: Emplacement of  all the Handlers \
    -->`utils/` : Emplacement of the render function and the fetching functions\
`static/` : Contains all the css files\
`templates/` : Contains all the html files\
`test/` : Where we put our test functions\
 

