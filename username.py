import requests
from socialscan.util import Platforms, sync_execute_queries

def handle_username(username:str):
    queries = [username]
    platforms = [Platforms.INSTAGRAM,Platforms.GITLAB,Platforms.REDDIT,Platforms.TUMBLR]
    results = sync_execute_queries(queries, platforms)
    for result in results:
       y_or_n(result)
    # check_github_username(username)
    check_youtube_username(username)

def check_youtube_username(username: str):
    url = f"https://www.youtube.com/@{username}"
    response = requests.get(url)
    if response.status_code == 200:
        print(f"Youtube:{y_or_n(check_youtube_username(username))}, Link: https://www.youtube.com/@{username}")
    else:
        print("Youtube: no")

def check_github_username(username: str):
    url = f"https://github.com/{username}"
    response = requests.get(url)
    if response.status_code == 200:
        
        print(f"Github:{y_or_n(check_github_username(username))} Link: https://github.com/{username}")
    else:
        print("Github: no")
    


def y_or_n(result):
    if result.link==None:
        print(f"{result.platform}: no")
    elif result.link != None:
        print(f"{result.platform}: yes, link:  {result.link}")