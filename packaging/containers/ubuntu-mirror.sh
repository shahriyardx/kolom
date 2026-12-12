# Use the kernel.org Ubuntu mirror over HTTPS with the CA bundle in this folder.
echo 'Acquire::https::CAInfo "/packaging/containers/ca.crt";' > /etc/apt/apt.conf.d/99kolom-ca
sed -i 's|http://archive.ubuntu.com|https://mirrors.edge.kernel.org|; s|http://security.ubuntu.com|https://mirrors.edge.kernel.org|' /etc/apt/sources.list.d/ubuntu.sources
