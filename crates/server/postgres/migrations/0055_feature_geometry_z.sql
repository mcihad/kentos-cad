-- KentOS CAD: a drawing object's PostGIS geometry carries its Zs (docs/adr/9407 decision 31). An XYZ object's
-- geometry has a Z at every position (geometry(…Z)); one mixing positions with and without a Z is in plan, nothing
-- made up. The server writes and reads it as ISO WKB (ST_GeomFromWKB with the row's SRID, ST_AsBinary), the data
-- drivers' codec. The rules' version is 2: `kentosd migrate` makes the rows of version 1 anew after the migrations
-- (the server serves only once every migration is applied); run again, it finishes what an interrupted run left.

comment on column kentos.feature.geom is
  'source_kind geom: the source (a point with its Z, the others in plan). source_kind cad: the projection of cad_definition, with its Zs when every position has one (docs/adr/9407 decision 31). ISO WKB in and out.';

comment on column kentos.feature.projection_version is
  'The rules the geometry was made by: 2 since docs/adr/9407 decision 31 (Zs). kentosd migrate makes older rows anew.';
