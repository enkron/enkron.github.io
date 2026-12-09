# [Sergei Belokon](/download/sbelokon.pdf)

| | |
| :- | -: |
| [Sydney](https://www.google.com/maps/place/Sydney,+Australia/@-33.8822117,151.2210432,15z) | [github.com/enkron](https://github.com/enkron) |
| [srj.belokon@gmail.com](mailto:srj.belokon@gmail.com) | [linkedin.com/in/sbelokon](https://linkedin.com/in/sbelokon) |
| [enkron.org](https://enkron.org) | [t.me/enkron](https://t.me/enkron) |

## About

### Summary

Devops engineer with a bachelor's degree in CS and ~{{total_work_period}} of
experience across systems, infrastructure and automation over SDLC. I mainly
act in the devops field: from writing developer pipelines to designing,
deploying and owning distributed multi-region CI infrastructures.

Recently my focus has shifted mainly to platform engineering and agentic
workflows for CI operations.

### Objective

Work in software engineering areas: platform engineering, DevOps, SRE,
kernel/user space, embedded systems or security

## Hard skills

**Languages (familiar: can read, debug and maintain code; write a bit)** \
Assembly (x86_64), C, Java, Groovy, Go, Rust

**Languages (proficient: can read, write, debug)** \
Python, Bash

**Tools & technologies** \
Vim, Git, Jenkins (JCasC, Job DSL), Kubernetes, Argo CD, Kustomize, Helm,
Terraform, Docker, Podman, Docker Swarm/Compose, cert-manager, Gateway
API/Envoy Gateway, HAProxy, Nginx, Cilium (eBPF), Talos Linux, FRRouting
(BGP), libvirt, QEMU, LXC, Ansible, Kerberos, sssd, BIND, systemd, SSH,
LVM, make, Nix, certbot, Vagrant, Karpenter, Argo Workflows, Fluent Bit,
Bitbucket Pipelines, Claude Code (agents, MCP)

**Databases** \
PostgreSQL, MySQL, Apache HBase

**Miscellaneous** \
AWS (EKS, Fargate, EC2, EFS/EBS (snapshots), RDS, S3, ECR, IAM/IRSA, ACM PCA,
Secrets Manager, KMS, VPC, Route53, ELB/NLB, CloudWatch Logs,
CloudFormation), Prometheus,
Alertmanager, Grafana, Grafana Mimir, JIRA, Confluence, Bitbucket, jFrog
Artifactory, Buildbot, Salesforce, Hadoop, Hive, Impala, Spark, Zookeeper,
Apache Kafka, Apache Tomcat

## Work Experience

| **[Morse Micro](https://morsemicro.com) (full-time)** | **Dec 2022 - Present ({{work_period: start="2022-12", end="present"}})** |
| :- | -: |
| Devops engineer | Sydney NSW, Australia |

Rebuilt the CI platform on AWS EKS, provisioned with Terraform across three
regional clusters, EFS-backed Jenkins controller, IRSA and SAML SSO. The
platform handles a verification lab of ~500 DUTs with the peak load of ~500
concurrent agent pods.

Moved the Jenkins agents from EKS Fargate to Karpenter-provisioned NodePools
and MostAllocated nodes packing. Reduced pods start time from ~60s to 2s with
warm cache.

Migrated every in-cluster workload out of Terraform state into GitOps (Argo CD)
with Kustomize, transferring ownership with SSA.

IaC: configured the Jenkins controller declaratively using JCasC, pipeline jobs
generated from a Job DSL seed and a shared Groovy library for the dev and
tester teams. Built CI for the controller image upgrades with the pinned tags
by digests. Configured Gateway rate limits for heavy REST calls.

Set in place EKS cluster upgrades rolled out out with minimal downtime.

Ran self-hosted Prometheus, Alertmanager, Grafana and Grafana Mimir with
long-term metrics on S3, dashboards and alert rules as code; container logs
pushed to CloudWatch through Fluent Bit.

Consolidated ingress onto a single Gateway API / Envoy Gateway data plane
behind an internal NLB. Retired ingress-nginx and HAProxy.
Automated certificate rotation through AWS Private CA and cert-manager.

Maintained around 30 container images for the firmware, FPGA and
certification toolchains, served from ECR with a Docker Hub pull-through
cache and the SOCI snapshotter for lazy pulls of large images.

Built AI agents for CI operations.

Before the EKS platform: built the original CI system on Jenkins, Docker
Swarm and HAProxy, with the first Prometheus, Grafana and Mimir monitoring
stack, Slack alerting and self-hosted runners for Bitbucket Pipelines.

| **[onsemi](https://onsemi.com) (full-time)** | **Nov 2021 - Oct 2022 ({{work_period: start="2021-11", end="2022-10"}})** |
| :- | -: |
| Devops engineer | St Petersburg City, Russia |

Developed Ansible playbooks for upgrading and deploying Confluence to the
stage and production environments, deployed and troubleshot a Bitbucket
mirror farm, and maintained the configuration for the Buildbot CI tool.

Developed a Python CLI utility for automatic migration from one CRM system
to another (Salesforce to JIRA).

Monitored the state of servers and administered Linux hosts (authentication,
logging, cleanup, provisioning new VMs and containers, networking problems
&c) along with the Atlassian stack (JIRA, Confluence, Bitbucket).

| **[EPAM Systems](https://epam.com) (full-time)** | **Jul 2018 - Nov 2021 ({{work_period: start="2018-07", end="2021-11"}})** |
| :- | -: |
| Systems engineer | St Petersburg City, Russia |

Started as a L2 support engineer in a big data field, keeping distributed
data processing clusters running (Hadoop, Hive, Impala, Spark, HBase,
Zookeeper, Apache Kafka) and learning Linux internals along the way (PAM,
cgroups, systemd, LVM &c).

Developed CI/CD pipelines for customers' applications on the big data
platform using Jenkins, Ansible, Python, Gitlab and Bash, automated
standard operations to cut manual routine work, and containerized a custom
data processing application with Docker.

Modeled and maintained AWS CloudFormation templates, refactored the Ansible
playbooks that configured the full infrastructure, configured Kerberos
authentication within the Hadoop cluster, and provided backup and disaster
recovery strategies (EBS snapshots, RDS Multi-AZ, S3 cross-region
replication).

| **self-employed** | **May 2016 - Jun 2018 ({{work_period: start="2016-05", end="2018-06"}})** |
| :- | -: |
| Independent | St Petersburg City, Russia |

Studied algorithms and data structures, software testing principles and
agile software development models.

## Projects

**[k8s-lab-v2.0](https://github.com/enkron/k8s-lab-v2.0)** \
Kubernetes lab on QEMU/aarch64 VMs: Talos Linux immutable nodes, Cilium eBPF
CNI in native routing mode with kube-proxy replaced. A two-tier BGP fabric (FRR
route reflector over iBGP, eBGP to a simulated edge router) on an IPv6-first
dualstack network. Successor to
[local-kubernetes-lab](https://github.com/enkron/local-kubernetes-lab).

**[enkron.org](https://github.com/enkron/enkron.github.io)** \
Static site generator in Rust that renders this CV, with a PDF writer and
AES-256-GCM encrypted entries decrypted in WebAssembly.

## Education

Peter the Great St. Petersburg Polytechnic University (SPbPU)

## Languages

English professional working proficiency \
IELTS test report form number: **22AU009114BELS468G** \
Russian native
