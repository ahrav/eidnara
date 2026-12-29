# The person's provider in this rig (after seats h225 and h229): Amazon Bedrock by keys of no account, through the
# proxy that answers as Bedrock under a certificate of its own. Sourced behind env.sh for setup and for sessions.
export AWS_ACCESS_KEY_ID=AKIDH250SCRIPTEDONLY
export AWS_SECRET_ACCESS_KEY=h250/scripted+only/secret
export AWS_REGION=us-east-1
export HTTPS_PROXY=http://127.0.0.1:${PEER_PORT}
export NODE_EXTRA_CA_CERTS=$C/peer/cert.pem
export H250_S=$(cat /home/tsw/research/outside/scratch-path.txt)
