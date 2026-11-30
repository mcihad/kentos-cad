-- KentOS CAD: a cloud project's form deployment (docs/adr/0771): who of the Veri girişi uses each published form, and
-- whether a sent record's decision needs another person (dört göz). The server's own record beside the project, not
-- the drawing's: a duplicate or a conversion does not take it (people's grants are not copied). Its shape is the
-- contract's (`kentos_contracts::FormDeployment`), checked by the application; the column keeps an object.

alter table kentos.project add column form_deployment jsonb not null default '{}'::jsonb
  check (jsonb_typeof(form_deployment) = 'object');
