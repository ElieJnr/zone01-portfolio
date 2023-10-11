# Ascii-Art-Web

# Authors 

muciss

emalo

edieng

# Description

Ascii-art-web consists in creating and running a server, in which it will be possible to use a web GUI (graphical user interface) 

# Usage

```bash
go run .
```

# Depedencies

"bufio"\
"bytes"\
"fmt"\
"net/http"\
"os"\
"strings"\
"text/template"

# Algorithm

We check first if the value of the file is valid.
Then From what the user writes in the input field we convert every character of the string and search for each character the matching starting line. then Thank to the Display function we are going to put as parameters : the banner that is going tobe selected by the user and the positions of the starting charaters of the string.
We will for each position run a for loop to be able to print the 8 next lines that will represent the whole representation of that character. We are doing so for all the characters of the string at the end we will have the transformation of the string that has been written by the user in the field text to his Ascii-Art representation