#!/bin/bash
git config --global credential.helper store
git clone https://learn.zone01dakar.sn/git/ousmasene/ascii-art-output.git
cd ascii-art-output
git config --global user.email "elie.jean.malo@gmail.com"
git config --global user.name "emalo"
code .
