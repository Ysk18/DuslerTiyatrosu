#!/usr/bin/env bash
# Creates the staging VM on Azure (ADR 0025, docs/deployment.md "Setting up the server").
# Run it once in Azure Cloud Shell (Bash), or anywhere with bash and the Azure CLI, on the
# subscription that pays for it (`az account set --subscription <name>`).
#
#   DNS_LABEL=solaris-staging DEPLOY_KEY=~/solaris-deploy.pub ADMIN_KEY=~/my-key.pub \
#     infra/azure/create-vm.sh
#
# Settings (environment variables):
#   DNS_LABEL       required; the host becomes <DNS_LABEL>.<LOCATION>.cloudapp.azure.com
#   DEPLOY_KEY      required; public key of the GitHub Actions deploy key (ssh-ed25519)
#   ADMIN_KEY       your own public key for the admin account (default ~/.ssh/id_ed25519.pub)
#   ADMIN_USER      admin account name, with sudo (default solaris-admin)
#   LOCATION        Azure region (default swedencentral, next to Supabase's Stockholm); pick the
#                   one nearest the Supabase project
#   RESOURCE_GROUP  default solaris-staging; deleting it deletes everything this script made
#   VM_NAME         default solaris-staging
#   VM_SIZE         default Standard_B2ts_v2 (2 vCPU, 1 GiB); Standard_B2als_v2 for 4 GiB
#
# It prints the values for GitHub (STAGING_HOST, STAGING_USER, STAGING_KNOWN_HOSTS). It never
# reads or prints a private key or a secret.
set -euo pipefail

: "${DNS_LABEL:?set DNS_LABEL, for example solaris-staging}"
: "${DEPLOY_KEY:?set DEPLOY_KEY to the .pub file of the deploy key}"
ADMIN_KEY=${ADMIN_KEY:-$HOME/.ssh/id_ed25519.pub}
ADMIN_USER=${ADMIN_USER:-solaris-admin}
LOCATION=${LOCATION:-swedencentral}
RESOURCE_GROUP=${RESOURCE_GROUP:-solaris-staging}
VM_NAME=${VM_NAME:-solaris-staging}
VM_SIZE=${VM_SIZE:-Standard_B2ts_v2}

here=$(cd "$(dirname "$0")" && pwd)

# A public key is one line; refuse anything else, above all a private key given by mistake.
public_key() {
  local file=$1 line
  [[ -f $file ]] || { echo "error: $file does not exist" >&2; exit 1; }
  if grep -q 'PRIVATE KEY' "$file"; then
    echo "error: $file is a private key; give the .pub file" >&2
    exit 1
  fi
  line=$(head -n 1 "$file")
  [[ $line =~ ^ssh-(ed25519|rsa)\ [A-Za-z0-9+/=]+(\ .*)?$ ]] \
    || { echo "error: $file is not an SSH public key" >&2; exit 1; }
  printf '%s' "$line"
}

deploy_key=$(public_key "$DEPLOY_KEY")
public_key "$ADMIN_KEY" >/dev/null
if [[ $deploy_key == "$(public_key "$ADMIN_KEY")" ]]; then
  echo "error: the deploy key must be its own key pair, not your admin key" >&2
  exit 1
fi

# Stops here when the CLI is missing or not logged in.
subscription=$(az account show --query name -o tsv)
echo "Subscription: $subscription"
echo "Creating $VM_NAME ($VM_SIZE) in $LOCATION, resource group $RESOURCE_GROUP"

# New pay-as-you-go subscriptions often cannot use a size in a region yet. Check before
# anything is created (and paid for).
# A restriction of type Zone only rules out some zones; this VM uses none.
sku=$(az vm list-skus --location "$LOCATION" --size "$VM_SIZE" --resource-type virtualMachines   --query "[?name=='$VM_SIZE'].name" -o tsv)
restrictions=$(az vm list-skus --location "$LOCATION" --size "$VM_SIZE" --resource-type virtualMachines   --query "[?name=='$VM_SIZE'] | [0].restrictions[?type=='Location'].reasonCode" -o tsv)
if [[ -z $sku ]]; then
  echo "error: $VM_SIZE does not exist in $LOCATION; set VM_SIZE or LOCATION" >&2
  exit 1
fi
if [[ -n $restrictions ]]; then
  echo "error: $VM_SIZE is restricted in $LOCATION here ($restrictions); try another LOCATION" >&2
  exit 1
fi

custom_data=$(mktemp)
trap 'rm -f "$custom_data"' EXIT
template=$(<"$here/cloud-init.yaml")
printf '%s\n' "${template//__DEPLOY_SSH_KEY__/$deploy_key}" >"$custom_data"

az group create --name "$RESOURCE_GROUP" --location "$LOCATION" --output none

# Standard public IP: static, so the host key and the DNS name stay with the VM.
# Standard SSD: the OS disk holds only the system, Docker images and Caddy's certificates.
az vm create \
  --resource-group "$RESOURCE_GROUP" \
  --name "$VM_NAME" \
  --image Ubuntu2404 \
  --size "$VM_SIZE" \
  --admin-username "$ADMIN_USER" \
  --ssh-key-values "$ADMIN_KEY" \
  --authentication-type ssh \
  --public-ip-sku Standard \
  --public-ip-address-dns-name "$DNS_LABEL" \
  --storage-sku StandardSSD_LRS \
  --os-disk-size-gb 32 \
  --nsg-rule SSH \
  --custom-data "$custom_data" \
  --output none

# Port 22 stays open to everyone: GitHub's runners have no fixed addresses. Only keys log in
# (cloud-init turns passwords off). 80 is needed for Let's Encrypt and the HTTPS redirect;
# 443 over UDP is HTTP/3.
nsg="${VM_NAME}NSG"
az network nsg rule create --resource-group "$RESOURCE_GROUP" --nsg-name "$nsg" \
  --name allow-http --priority 1010 --direction Inbound --access Allow \
  --protocol Tcp --destination-port-ranges 80 --output none
az network nsg rule create --resource-group "$RESOURCE_GROUP" --nsg-name "$nsg" \
  --name allow-https --priority 1020 --direction Inbound --access Allow \
  --protocol '*' --destination-port-ranges 443 --output none

host=$(az network public-ip show --resource-group "$RESOURCE_GROUP" \
  --name "${VM_NAME}PublicIP" --query dnsSettings.fqdn -o tsv)

# The host key is read through Azure (authenticated), not over the network, so a machine in
# the middle cannot give us its own key to pin.
echo "Waiting for the first-boot setup to finish..."
message=$(az vm run-command invoke --resource-group "$RESOURCE_GROUP" --name "$VM_NAME" \
  --command-id RunShellScript \
  --scripts 'cloud-init status --wait >/dev/null; cloud-init status; cat /etc/ssh/ssh_host_ed25519_key.pub' \
  --query 'value[0].message' -o tsv)
host_key=$(grep -o -m 1 'ssh-ed25519 [A-Za-z0-9+/=]*' <<<"$message" || true)
if ! grep -q 'status: done' <<<"$message" || [[ -z $host_key ]]; then
  echo "error: the first-boot setup did not finish; output:" >&2
  echo "$message" >&2
  exit 1
fi

cat <<EOF

Done. Set these in GitHub (Settings -> Environments -> staging):
  variable STAGING_HOST         $host
  variable STAGING_USER         deploy
  secret   STAGING_KNOWN_HOSTS  $host $host_key
  secret   STAGING_SSH_KEY      the private half of $DEPLOY_KEY

Next: docs/deployment.md, "Setting up the server", from step 3 (/opt/solaris/.env).
Admin login: ssh $ADMIN_USER@$host
EOF
