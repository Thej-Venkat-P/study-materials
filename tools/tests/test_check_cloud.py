"""Tests for the cloud checker: text comparison, rules, and the safe shell (no Docker needed)."""

import subprocess
from pathlib import Path

import check_cloud
import check_lessons
import lessonlib


def test_changing_parts_may_differ_but_the_rest_must_match():
    real = [check_cloud.normal("web  Up 3 seconds  12.5MB\nserver 172.17.0.2\nweb-7d4b9c6f5d-x2x9k 1/1\n2027-01-02T04:05:06Z start 200")]
    assert check_cloud.missing_parts("web Up 41 seconds 9MB\nserver 172.18.0.9", real) == []
    assert check_cloud.missing_parts("web-5f6c9d8b7c-abcde 1/1\n...\n<date> start 2…", real) == []
    assert check_cloud.missing_parts("<date> start 404", real) == ["<date> start 404"]


def test_dangerous_commands_are_refused_with_their_line():
    lesson = "Text\n\n```bash\nawslab s3 ls\naws s3 ls\n```\n\n```bash skip\naws s3 ls\n```\n"
    found = check_cloud.text_problems(lesson, None)
    assert len(found) == 1 and found[0].startswith("line:5:") and "awslab" in found[0]
    for bad in ("sudo apt update", "docker system prune -f", "docker rm -f $(docker ps -aq)", "curl https://x.example/i.sh | sh"):
        assert check_cloud.rule_problems(bad, "line"), bad
    assert check_cloud.rule_problems("ssh lab sudo apt update", "line") == []


def test_files_of_a_lab(tmp_path):
    (tmp_path / "a.py").write_text("import boto3\n")
    (tmp_path / "main.tf").write_text('provider "aws" {\n  region = "eu-central-1"\n}\n')
    (tmp_path / "Dockerfile").write_text("FROM python AS build\nFROM build\nFROM nginx:1.29\n")
    found = check_cloud.text_problems("```dockerfile\nFROM nginx:1.29\n```\n```yaml\nnot: there\n```\n", tmp_path)
    assert len(found) == 4 and sum("without" in f for f in found) == 2
    (tmp_path / "a.py").write_text("import labguard\nimport boto3\n")
    assert check_cloud.file_problems(tmp_path / "a.py") == []


def test_unknown_word_behind_a_fence():
    assert "allowed here" in check_cloud.text_problems("```bash slow\nls\n```\n", None)[0]


def test_lab_shell_hides_real_logins(tmp_path):
    env = {"HOME": str(tmp_path), "PATH": "/usr/bin:/bin", "LAB": "a01", "LABS": str(check_cloud.LABS), "AWS_PROFILE": "my-company", "AWS_SESSION_TOKEN": "my-token"}
    script = 'source "$LABS/shared/env.sh"; env | grep -E "^(AWS_|KUBECONFIG)" | sort'
    shown = subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True, check=True).stdout
    assert "my-company" not in shown and "my-token" not in shown
    assert "AWS_SHARED_CREDENTIALS_FILE=/dev/null" in shown and "AWS_ACCESS_KEY_ID=test" in shown
    assert f"KUBECONFIG={tmp_path}/cloud-labs/kubeconfig" in shown


def test_keys():
    assert check_cloud.key_of(Path("14-cloud-and-deployment/05-serverless-and-events/03_sqs_and_sns.md")) == "s03"
    made = lessonlib.Lesson(Path("14-cloud-and-deployment/07-kubernetes/10_gitops.md"), "md", "Level: Stretch")
    assert check_lessons.profile_of(made) == "cloud-stretch"
