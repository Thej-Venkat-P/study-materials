# JupyterLab / Python practice image for study_materials (local study only)
FROM python:3.14-slim

WORKDIR /workspace

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    curl \
    git \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Same dependencies as the host setup (README → Setup), including the local studykit helpers.
# The repo is bind-mounted over /workspace at runtime, so the editable studykit install keeps working.
COPY requirements.txt /workspace/requirements.txt
COPY tools /workspace/tools
RUN pip install --no-cache-dir -r requirements.txt \
    && pip install --no-cache-dir torch --index-url https://download.pytorch.org/whl/cpu \
    && pip install --no-cache-dir psycopg2-binary sqlalchemy ipywidgets

EXPOSE 8888

# Local study only: empty token. Do not publish this port publicly.
ENV JUPYTER_TOKEN=""
CMD ["jupyter", "lab", "--ip=0.0.0.0", "--port=8888", "--no-browser", "--allow-root", "--ServerApp.token=", "--ServerApp.password="]
