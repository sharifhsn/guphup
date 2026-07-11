# AWS deployment reference (non-deploying)

This directory is an operational reference, not infrastructure-as-code. Nothing
here provisions or changes AWS resources. A production deployment requires an
explicit human approval for the target account, region, release image, database
change, and rollback plan.

## Reference topology

- Build the backend `Dockerfile` once in CI, scan it, identify it by immutable
  digest, and publish it to ECR. Do not build on production hosts.
- Run at least two private-subnet EC2 instances behind an internet-facing ALB.
  Instances pull the approved ECR digest and run the API container under a
  service manager. Prefer an Auto Scaling Group for replacement and rollout.
- Use PostgreSQL 16+ on encrypted Multi-AZ RDS with automated backups and a
  deletion-protected production instance.
- Put database and LiveKit Cloud credentials in Secrets Manager. Grant the EC2
  instance role access only to the named application secrets. Never place
  secret values in user data, AMIs, logs, tags, or source control.
- Keep LiveKit Cloud as the production media service. The Compose `local-media`
  profile and LiveKit `--dev` mode are forbidden in production.

## Network boundaries

The ALB security group accepts HTTPS/443 from intended clients and redirects
HTTP/80 to HTTPS. The API security group accepts its application port only from
the ALB security group. The RDS security group accepts PostgreSQL/5432 only from
the API security group and from any separately approved migration runner group.
Instances and RDS have no public IP addresses. Restrict egress where practical,
while allowing ECR, CloudWatch, Secrets Manager, and LiveKit Cloud connectivity.

## Health and deployment

The ALB health check uses `/health/ready`; process supervision may use
`/health/live`. A release job should, after approval:

1. Resolve and record the immutable image digest and current healthy digest.
2. Take/verify the required RDS snapshot or point-in-time recovery window.
3. Run the image's one-shot `migrate` command as a dedicated job with no public
   listener. Stop on any non-zero status; only backward-compatible migrations
   should precede application rollout.
4. Roll instances gradually, requiring ALB readiness before draining the prior
   instances. Verify API error rate, latency, database saturation, and logs.

The migration job and API use the same image and schema contract. Production
must set `GUPHUP_DEV_AUTH=false`; the `X-Guphup-Dev-User` shim is local-only.
The current service has no production identity verifier, so this reference must
not be used for an internet-facing rollout until Apple/OIDC authentication is
implemented and exercised.

## Rollback

For application regressions, halt the rollout and restore the recorded prior
image digest. Database migrations are forward-only: deploy a reviewed corrective
migration rather than automatically reversing data changes. If a destructive
schema incident requires RDS recovery, obtain incident-commander approval,
restore to a new instance, validate it, and deliberately switch the application
secret/endpoint. Record every approval and digest in the deployment log.
