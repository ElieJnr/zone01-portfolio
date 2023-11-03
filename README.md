# Groupie-Tracker-Search-bar

## Authors 
[muciss](https://learn.zone01dakar.sn/git/muciss)

[emalo](https://learn.zone01dakar.sn/git/emalo)

[edieng](https://learn.zone01dakar.sn/git/edieng)

## Description

Groupie tracker search bar consists of creating a functional program that searches, inside your website, for a specific text input. So the focus of this project is to create a way for the client to search a member or artist or any other attribute in the data system you made. 

## Usage

### Run it with Docker

```bash
git clone https://learn.zone01dakar.sn/git/emalo/groupie-tracker

cd groupie-tracker

bash Docker_run.sh
```

### Run it in the Terminal Directly

```bash
go run .
```

 ## How it Works
1. You can type something in the searchbar if it matches something then it will display the name and the image of the corresponding research.
2. You can type something specifying the structure(date, creationdate, artist/band) Ex: "1973# creationDate" i will display the matching artist that hase a creation date 1973

## Disclaimer
When you search something it is going to search the matching strings. So for exemple if you are looking for "paris" for exemple it is going to display the name and the image of the artists/band.\
If what you are searching is matching nothing then you will be redirect to the HomePage

## Structure
 `main.go` : Entry point of the application\
 `internals/` : Contains \
    --> `handlers/`: Emplacement of  all the Handlers \
    -->`utils/` : Emplacement of the render function \
    -->`models` : Emplacement of the fetching functions\
`static/` : Contains all the css files\
`templates/` : Contains all the html files\
`test/` : Where we put our test functions\
 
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


