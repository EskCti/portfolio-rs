-- Schemas por Bounded Context (fronteiras de dados espelhando os módulos do domínio).
CREATE SCHEMA IF NOT EXISTS identity_access;
CREATE SCHEMA IF NOT EXISTS site_settings;
CREATE SCHEMA IF NOT EXISTS catalog;
CREATE SCHEMA IF NOT EXISTS content_publishing;
CREATE SCHEMA IF NOT EXISTS contact;

-- Todo timestamptz gravado pelo app usa UTC (RNF de portabilidade do alvo).
SET timezone TO 'UTC';
