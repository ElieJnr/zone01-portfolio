# # !/usr/bin/env python3

# import os

# def main():
#     print("<!DOCTYPE html>\n")
#     print("<html><body><h1>Hello from the Common Gateway Interface!</h1></body></html>")

# Call the main function
# if __name__ == "__main__":
#     main()


import sys

def main():
    files = sys.argv[1].split(",")
    folders = sys.argv[2].split(",")

    print("<!DOCTYPE html>\n")
    print("<html>")
    print("<body>")
    print("<h1>Files</h1>")
    for file in files:
        print(f"<p>{file.split("/")[-1]}</p>")
    print("<h1>Folders</h1>")
    for folder in folders:
        print(f"<a href='{folder}'>{folder.split("/")[-1]}</a><br>")
    print("</body>")
    print("</html>")

if __name__ == "__main__":
    main()