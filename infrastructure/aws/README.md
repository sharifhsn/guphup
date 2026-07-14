# AWS staging reference

This directory contains optional CloudFormation for a single ARM64 EC2 trusted-
test environment. It runs the Rust API, PostgreSQL, self-hosted LiveKit, and
Caddy on one instance and sends container logs to CloudWatch.

It is **not production infrastructure**:

- The API uses development header identities and is unsuitable for untrusted
  internet users.
- PostgreSQL lives on the instance's encrypted root volume and has no automated
  backup or high availability.
- One instance is a single point of failure.
- HTTPS and WebRTC ports must be internet reachable for mobile clients, media,
  and automatic certificate issuance.
- The template creates billable AWS resources.

The `UnsafeDevAuthAcknowledgement` parameter deliberately has no default. A
deployer must explicitly acknowledge the temporary public development-auth
boundary. Implement real authentication before using this topology beyond a
small trusted test.

## Prerequisites

- An AWS account and authenticated AWS CLI profile
- A VPC and public subnet whose route table reaches an internet gateway
- Docker Buildx capable of producing `linux/arm64`
- The AWS CLI and a reviewed target region

No account IDs, profiles, VPCs, subnets, credentials, or live endpoints are
checked into this repository.

## 1. Create the retained ECR registry

```bash
aws cloudformation deploy \
  --profile <aws-profile> \
  --region <aws-region> \
  --stack-name guphup-staging-registry \
  --template-file infrastructure/aws/registry.yaml \
  --parameter-overrides RepositoryName=guphup-staging-api
```

Build the backend for ARM64, push it, scan it, and resolve the immutable digest.
Pass `repository@sha256:...` to the application stack; tags are rejected by the
template.

## 2. Deploy the trusted-test stack

```bash
aws cloudformation deploy \
  --profile <aws-profile> \
  --region <aws-region> \
  --stack-name guphup-staging \
  --capabilities CAPABILITY_IAM \
  --template-file infrastructure/aws/staging.yaml \
  --parameter-overrides \
    ImageUri='<account>.dkr.ecr.<region>.amazonaws.com/guphup-staging-api@sha256:<digest>' \
    RepositoryName=guphup-staging-api \
    VpcId=<vpc-id> \
    SubnetId=<public-subnet-id> \
    UnsafeDevAuthAcknowledgement=I_UNDERSTAND_DEV_AUTH_IS_PUBLIC
```

CloudFormation outputs the temporary `sslip.io` API and LiveKit URLs, instance
ID, Elastic IP, and log-group name. Administration is through Systems Manager;
the template exposes no SSH port.

Validate the output URL with:

```bash
curl --fail '<api-url>/health/ready'
GUPHUP_SMOKE_API_URL='<api-url>' make media-smoke
aws logs tail '<log-group>' --profile <aws-profile> --region <aws-region> --since 10m
```

The API image and supporting PostgreSQL, LiveKit, and Caddy images are pinned by
digest. Update those digests deliberately after reviewing upstream releases and
scans.

## Teardown

```bash
aws cloudformation delete-stack \
  --profile <aws-profile> \
  --region <aws-region> \
  --stack-name guphup-staging
```

Deleting the application stack deletes the instance and its database volume.
The separate ECR stack and repository are retained intentionally; remove them
only after confirming no release evidence is needed.

## Production reference

A production deployment should use at least two private-subnet API instances
behind an ALB, encrypted Multi-AZ RDS with backups and deletion protection,
real identity verification, managed secrets, controlled migrations, metrics and
alerts, and a tested digest rollback. The ALB must never proxy the media plane.
LiveKit Cloud or a separately scaled media cluster remains independent from the
Rust control plane.
