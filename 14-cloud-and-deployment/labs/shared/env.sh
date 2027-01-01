# shellcheck shell=bash
# Settings of the lab shell. `./lab start …` reads this file, and tools/check_cloud.py does the same.
# Needs LAB (c03) and LABS (the folder labs/).

# shellcheck disable=SC1090
if [[ $- == *i* && -f ~/.bashrc ]]; then source ~/.bashrc; fi

: "${LAB:?open a lab with ./lab start}" "${LABS:?open a lab with ./lab start}"
export LAB LABS
export PATH="$LABS/shared/bin:$PATH"

# Nothing in this shell can reach a real AWS account: made-up keys, no profile, no login of this machine.
for name in $(compgen -e | grep '^AWS_'); do unset "$name"; done
export AWS_ACCESS_KEY_ID=test AWS_SECRET_ACCESS_KEY=test
export AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null
export AWS_EC2_METADATA_DISABLED=true AWS_PAGER="" AWS_REGION=eu-central-1 AWS_DEFAULT_REGION=eu-central-1
export AWS_ENDPOINT_URL=http://127.0.0.1:9        # nobody listens there; awslab puts in the right port

# Clusters: a file of its own, so kubectl never sees the clusters you use at work.
export LAB_CLUSTER="${LAB_CLUSTER:-lab}"
export KUBECONFIG="${LAB_HOME:-$HOME/cloud-labs}/kubeconfig"
unset name

PS1="(lab $LAB) \W \$ "
