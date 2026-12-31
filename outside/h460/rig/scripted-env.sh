# The person's shell for the one session in which the rules are stated: keys of no account, and the scripted extractor
# in Bedrock's place (seat h460). No profile: the daemon takes AWS_* keys of the environment where AWS_PROFILE is unset.
source /data/tsw/tmp/h460.7n0T02/rig/person-env.sh
unset AWS_PROFILE AWS_CONFIG_FILE
export AWS_ACCESS_KEY_ID=AKIDH460SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h460/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:18460
export NODE_EXTRA_CA_CERTS=$S/peer/cert.pem
