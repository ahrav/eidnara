# the environment of everything seat h188 starts: the refusing proxy, loopback excepted
export PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:$PATH
export HTTPS_PROXY=http://127.0.0.1:18188 HTTP_PROXY=http://127.0.0.1:18188 ALL_PROXY=http://127.0.0.1:18188
export https_proxy=http://127.0.0.1:18188 http_proxy=http://127.0.0.1:18188 all_proxy=http://127.0.0.1:18188
export NO_PROXY=127.0.0.1,localhost,::1 no_proxy=127.0.0.1,localhost,::1
export NODE_EXTRA_CA_CERTS=$S/proxy/ca.pem
export TMPDIR=$S/t
