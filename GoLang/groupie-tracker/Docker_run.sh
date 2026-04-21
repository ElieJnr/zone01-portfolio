docker image build -f DockerFile -t groupie .

docker run --detach -p 8080:8080 groupie