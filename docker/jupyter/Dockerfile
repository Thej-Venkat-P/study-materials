# Jupyter / Python practice image for study_materials
FROM python:3.12-slim

WORKDIR /workspace

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    curl \
    git \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt /tmp/requirements.txt
RUN pip install --no-cache-dir -r /tmp/requirements.txt \
    && pip install --no-cache-dir \
      psycopg2-binary \
      sqlalchemy \
      jupyterlab \
      ipywidgets

EXPOSE 8888

# Local study only: empty token. Do not publish this port publicly.
ENV JUPYTER_TOKEN=""
CMD ["jupyter", "lab", "--ip=0.0.0.0", "--port=8888", "--no-browser", "--allow-root", "--ServerApp.token=", "--ServerApp.password="]
