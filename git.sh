#!/bin/bash
git config --global credential.helper store
git clone https://learn.zone01dakar.sn/git/emalo/ascii-art-web-stylize.git
cd ascii-art-web-stylize
git config --global user.email "elie.jean.malo@gmail.com"
git config --global user.name "emalo"
code .
