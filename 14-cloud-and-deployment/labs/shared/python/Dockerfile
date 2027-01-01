# Python with boto3 for the AWS labs, so that nothing has to be installed on your computer.
FROM python:3.14-slim
RUN pip install --no-cache-dir --root-user-action=ignore boto3==1.45.11
COPY labguard.py /usr/local/lib/python3.14/site-packages/
WORKDIR /lab
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
ENTRYPOINT ["python"]
