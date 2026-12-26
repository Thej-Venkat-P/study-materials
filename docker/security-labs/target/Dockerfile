# Practice target: a few harmless services that greet every visitor, for the reconnaissance lesson.
FROM python:3.14-slim
COPY server.py forward.py /srv/
USER nobody
CMD ["python", "-u", "/srv/server.py"]
