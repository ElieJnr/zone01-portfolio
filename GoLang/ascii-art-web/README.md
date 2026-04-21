# Ascii-Art-Web-Stylize

## Authors 
[muciss](https://learn.zone01dakar.sn/git/muciss)

[emalo](https://learn.zone01dakar.sn/git/emalo)

[edieng](https://learn.zone01dakar.sn/git/edieng)

## Description

Ascii-art-stylize consists on making your site  more appealing, interactive and intuitive, more user friendly and give more feedback to the user.
 

## Usage

```bash
git clone https://learn.zone01dakar.sn/git/emalo/ascii-art-web-stylize.git

cd ascii-art-web-stylize

go run .
```

## Depedencies

`bufio`\
`bytes`\
`fmt`\
`net/http`\
`os`\
`strings` \
`strconv` \
`text/template`

## Algorithm

We check first if the value of the file is valid.
Then From what the user writes in the input field we convert every character of the string and search for each character the matching starting line. then Thank to the Display function we are going to put as parameters : the banner that is going tobe selected by the user and the positions of the starting charaters of the string.
We will for each position run a for loop to be able to print the 8 next lines that will represent the whole representation of that character. We are doing so for all the characters of the string at the end we will have the transformation of the string that has been written by the user in the field text to his Ascii-Art representation
