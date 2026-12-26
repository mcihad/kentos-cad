"""Library replacement validates existing scene references before any definition is written."""
from pathlib import Path
import copy
import json
import tempfile
import unittest
from kentos import cad

ROOT = Path(__file__).resolve().parents[2]


class BlockPublicationUpgrade(unittest.TestCase):
    def source(self):
        doc, library = drawing('block-publication')
        source = library['blocks'][0]
        source['card']['publication']['release'] = 3
        source['card']['publication']['typeName'] = 'Donatılı tek kanat'
        source['entities'].append(dict(kind='line', id=5, layerId='', attrs={},
                                       a=dict(x=.2, y=.2), b=dict(x=.4, y=.4)))
        args = dict(from_=doc.blocks()[0].id, to=source['id'],
                    uids=[list(doc.entities())[1].uid], library=json.dumps(library, ensure_ascii=False))
        return doc, library, args

    def test_selected_publication_guarded_upgrade_roundtrips_and_undo_restores_exact_source(self):
        doc, library, args = self.source()
        before = doc.to_bytes()
        old_entities = [r.entity.to_json() for r in doc.entities()]
        old_block = doc.blocks()[0].to_json()
        plan = cad.blocks.replace.answer(doc, **args, op='plan')
        self.assertEqual(plan.status, 'completed')
        self.assertEqual(doc.to_bytes(), before)
        result = cad.blocks.replace(doc, **args, expected=cad.Expected(plan=plan.plan_id))
        self.assertEqual(result.replaced, args['uids'])
        self.assertEqual(len(result.added), 1)
        self.assertNotEqual(result.target, args['from_'])
        self.assertEqual(doc.blocks()[0].to_json(), old_block)
        after = doc.to_bytes()
        self.assertEqual(cad.Document.from_bytes(after).to_bytes(), after)
        entities = [r.entity.to_json() for r in doc.entities()]
        self.assertEqual(entities[0], old_entities[0])
        self.assertEqual(entities[2], old_entities[2])
        self.assertEqual(entities[1]['parameters'], old_entities[1]['parameters'])
        self.assertEqual(entities[1]['block'], result.target)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)
        doc.redo()
        self.assertEqual(doc.to_bytes(), after)
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'upgraded.dxf';doc.save(path)
            self.assertEqual(cad.Document.open(path).to_bytes(),after)

    def test_publication_reuses_target_and_keeps_old_definition_for_the_rest(self):
        doc, _, args = self.source()
        first = cad.blocks.replace(doc, **args)
        first_bytes = doc.to_bytes()
        args['uids'] = [next(doc.entities()).uid]
        second = cad.blocks.replace(doc, **args)
        self.assertEqual(first.target, second.target)
        self.assertEqual(len(doc.blocks()), 2)
        self.assertNotIn('added', second.to_json())
        doc.undo();self.assertEqual(doc.to_bytes(),first_bytes)

    def test_older_unrelated_and_unit_semantic_changes_refuse_in_all_modes(self):
        for change in ('older','family','type','units','plain','version'):
            doc, library, args = self.source()
            b=library['blocks'][0]
            if change=='older': b['card']['publication']['release']=2
            elif change in ('family','type'): b['card']['publication'][change+'Id']='11111111-2222-4333-8444-555555555555'
            elif change=='units': b['units']='unitless'
            elif change=='plain': b.pop('dynamic')
            else: library['version']=1
            args['library']=json.dumps(library,ensure_ascii=False)
            before=doc.to_bytes()
            for op in ('validate','plan','execute'):
                result=cad.blocks.replace.answer(doc,**args,op=op)
                self.assertEqual(result.status,'failed',(change,op,result))
                self.assertEqual(doc.to_bytes(),before)

    def test_changed_source_after_review_cannot_apply_the_old_plan(self):
        doc, library, args = self.source()
        before=doc.to_bytes()
        plan=cad.blocks.replace.answer(doc,**args,op='plan')
        library['blocks'][0]['description']='Önizlemeden sonra değişti'
        args['library']=json.dumps(library,ensure_ascii=False)
        answer=cad.blocks.replace.answer(doc,**args,expected=cad.Expected(plan=plan.plan_id))
        self.assertNotEqual(answer.status,'completed')
        self.assertEqual(doc.to_bytes(),before)


def drawing(name="dynamic-blocks"):
    doc = cad.Document.from_bytes((ROOT / f"fixtures/kcad/v2/{name}.kcad").read_bytes())
    library = json.loads(cad.blocks.edit(doc, operation="export").library)
    return doc, library


class BlockLibraryUpdate(unittest.TestCase):
    def unchanged_refusal(self, doc, library, code):
        before = doc.to_bytes()
        for operation in ("validate", "plan", "execute"):
            answer = cad.blocks.edit.answer(
                doc, operation="import", library=json.dumps(library, ensure_ascii=False),
                replace=True, op=operation,
            )
            self.assertEqual(answer.status, "failed", operation)
            self.assertEqual(answer.error.code, code)
            self.assertEqual(answer.error.path, "library")
            self.assertEqual(doc.to_bytes(), before)
            self.assertEqual(cad.Document.from_bytes(before).to_bytes(), before)

    def test_removing_dynamic_behavior_refuses_and_keeps_the_source_saveable(self):
        doc, library = drawing()
        library["blocks"][0].pop("dynamic")
        self.unchanged_refusal(doc, library, "invalid_parameter_value")

    def test_tightening_a_parameter_refuses_when_a_scene_override_would_be_invalid(self):
        doc, library = drawing()
        dynamic = library["blocks"][0]["dynamic"]
        dynamic["parameters"] = [p for p in dynamic["parameters"] if p["kind"] != "lookup"]
        width = next(p for p in dynamic["parameters"] if p["name"] == "Genişlik")
        width["rule"]["max"] = .95  # Existing root insert has 1.0 m; default .9 m remains valid.
        self.unchanged_refusal(doc, library, "invalid_parameter_value")

    def test_disallowing_a_moved_attribute_refuses_without_dropping_its_position(self):
        doc, library = drawing("block-cards")
        found = False
        for block in library["blocks"]:
            for attribute in block.get("attributes", []):
                if attribute["tag"] == "NO" and attribute.get("movable"):
                    attribute["movable"] = False
                    found = True
        self.assertTrue(found)
        self.unchanged_refusal(doc, library, "attribute_not_movable")

    def test_drawing_file_redefinition_also_refuses_invalid_existing_values(self):
        doc, _ = drawing()
        source, _ = drawing()
        cad.blocks.edit(source, operation="dynamic", block=source.blocks()[0].id, dynamic=None)
        before = doc.to_bytes()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "plain.dxf"
            source.save(path)
            for operation in ("validate", "plan", "execute"):
                answer = cad.file.import_.block.answer(
                    doc, path=str(path), mode="blocks", replace=True, op=operation,
                )
                self.assertEqual(answer.status, "failed")
                self.assertEqual(answer.error.code, "block_refused")
                self.assertEqual(answer.error.path, "path")
                self.assertEqual(doc.to_bytes(), before)
                self.assertEqual(cad.Document.from_bytes(before).to_bytes(), before)

    def test_compatible_definition_update_keeps_all_instance_data_and_one_undo(self):
        doc, library = drawing()
        before = doc.to_bytes()
        entities = [r.entity.to_json() for r in doc.entities()]
        target = copy.deepcopy(library["blocks"][0])
        target["entities"].append(dict(kind="line", id=5, layerId="", attrs={},
                                      a=dict(x=.06, y=.45), b=dict(x=.3, y=.45)))
        library["blocks"][0] = target
        arguments = dict(operation="import", library=json.dumps(library, ensure_ascii=False), replace=True)
        plan = cad.blocks.edit.answer(doc, **arguments, op="plan")
        self.assertEqual(plan.status, "completed")
        self.assertEqual(doc.to_bytes(), before)
        answer = cad.blocks.edit.answer(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
        self.assertEqual(answer.status, "completed")
        self.assertEqual([r.entity.to_json() for r in doc.entities()], entities)
        self.assertEqual(len(doc.blocks()[0].entities), 5)
        saved = doc.to_bytes()
        self.assertEqual(cad.Document.from_bytes(saved).to_bytes(), saved)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)


class BlockLibraryBatchUpdate(unittest.TestCase):
    def nested_library(self):
        doc, library = drawing()
        child = copy.deepcopy(library["blocks"][0])
        child["id"] = "22222222-3333-4444-8555-666666666666"
        child["name"] = "Yeni çocuk"
        parent = library["blocks"][0]
        parent["entities"].append(dict(kind="insert", id=5, layerId="", attrs={},
                                       block=child["id"], p=dict(x=1.5, y=0),
                                       scale=1, rotation=0, parameters={"Genişlik": 1.0}))
        library["blocks"].append(child)
        return doc, library

    def apply_and_check(self, doc, library):
        before = doc.to_bytes()
        entities = [r.entity.to_json() for r in doc.entities()]
        arguments = dict(operation="import", library=json.dumps(library), replace=True)
        validated = cad.blocks.edit.answer(doc, **arguments, op="validate")
        self.assertEqual(validated.status, "completed", str(validated.error))
        plan = cad.blocks.edit.answer(doc, **arguments, op="plan")
        self.assertEqual(plan.status, "completed", str(plan.error))
        self.assertEqual(doc.to_bytes(), before)
        answer = cad.blocks.edit.answer(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
        self.assertEqual(answer.status, "completed", str(answer.error))
        self.assertEqual([r.entity.to_json() for r in doc.entities()], entities)
        saved = doc.to_bytes()
        self.assertNotEqual(saved, before)
        self.assertEqual(cad.Document.from_bytes(saved).to_bytes(), saved)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)
        doc.redo()
        self.assertEqual(doc.to_bytes(), saved)

    def test_new_child_and_existing_parent_update_together_in_either_library_order(self):
        for reverse in (False, True):
            with self.subTest(reverse=reverse):
                doc, library = self.nested_library()
                if reverse:
                    library["blocks"].reverse()
                self.apply_and_check(doc, library)
                blocks = {b.name: b for b in doc.blocks()}
                parent = blocks["Kapı (dinamik)"]
                self.assertEqual(parent.entities[-1].block, blocks["Yeni çocuk"].id)

    def test_nested_parameter_rename_updates_parent_and_child_as_one_valid_set(self):
        doc, library = self.nested_library()
        # Establish the starting graph with its child first; old sequential import
        # cannot add the child and replace the existing parent in one command.
        cad.blocks.edit(doc, operation="import", library=json.dumps(dict(
            format=library["format"], version=library["version"], blocks=[library["blocks"][1]])))
        cad.blocks.edit(doc, operation="import", library=json.dumps(library), replace=True)
        library = json.loads(cad.blocks.edit(doc, operation="export").library)
        parent = next(b for b in library["blocks"] if b["name"] == "Kapı (dinamik)")
        child = next(b for b in library["blocks"] if b["name"] == "Yeni çocuk")
        child["dynamic"] = json.loads(json.dumps(child["dynamic"], ensure_ascii=False).replace(
            "Genişlik", "Açıklık"))
        nested = parent["entities"][-1]
        nested["parameters"]["Açıklık"] = nested["parameters"].pop("Genişlik")
        self.apply_and_check(doc, library)
        exported = json.loads(cad.blocks.edit(doc, operation="export").library)
        child = next(b for b in exported["blocks"] if b["name"] == "Yeni çocuk")
        self.assertIn("Açıklık", [p["name"] for p in child["dynamic"]["parameters"]])
        parent = next(b for b in exported["blocks"] if b["name"] == "Kapı (dinamik)")
        self.assertEqual(parent["entities"][-1]["parameters"], {"Açıklık": 1.0})

    def test_file_import_brings_a_new_child_and_updates_its_existing_parent_together(self):
        source, library = self.nested_library()
        cad.blocks.edit(source, operation="import", library=json.dumps(dict(
            format=library["format"], version=library["version"], blocks=[library["blocks"][1]])))
        cad.blocks.edit(source, operation="import", library=json.dumps(library), replace=True)
        doc, _ = drawing()
        before = doc.to_bytes()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "nested.dxf"
            source.save(path)
            arguments = dict(path=str(path), mode="blocks", replace=True)
            plan = cad.file.import_.block.answer(doc, **arguments, op="plan")
            self.assertEqual(plan.status, "completed", str(plan.error))
            self.assertEqual(doc.to_bytes(), before)
            cad.file.import_.block(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
            after = doc.to_bytes()
            self.assertEqual(len(doc.blocks()), 2)
            self.assertEqual(cad.Document.from_bytes(after).to_bytes(), after)
            doc.undo()
            self.assertEqual(doc.to_bytes(), before)
            doc.redo()
            self.assertEqual(doc.to_bytes(), after)

    def test_file_import_coordinates_a_nested_parameter_rename(self):
        source, library = self.nested_library()
        child_file = dict(format=library["format"], version=library["version"], blocks=[library["blocks"][1]])
        cad.blocks.edit(source, operation="import", library=json.dumps(child_file))
        cad.blocks.edit(source, operation="import", library=json.dumps(library), replace=True)
        doc = cad.Document.from_bytes(source.to_bytes())
        before = doc.to_bytes()
        # Prepare a valid source independently of the new batch writer: detach
        # its nested reference, rename the child, then restore the adapted parent.
        parent = library["blocks"][0]
        nested = parent["entities"].pop()
        cad.blocks.edit(source, operation="import", library=json.dumps(library), replace=True)
        library["blocks"][1]["dynamic"] = json.loads(json.dumps(
            library["blocks"][1]["dynamic"], ensure_ascii=False).replace("Genişlik", "Açıklık"))
        cad.blocks.edit(source, operation="import", library=json.dumps(library), replace=True)
        nested["parameters"]["Açıklık"] = nested["parameters"].pop("Genişlik")
        parent["entities"].append(nested)
        cad.blocks.edit(source, operation="import", library=json.dumps(library), replace=True)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "renamed.dxf"
            source.save(path)
            arguments = dict(path=str(path), mode="blocks", replace=True)
            plan = cad.file.import_.block.answer(doc, **arguments, op="plan")
            self.assertEqual(plan.status, "completed", str(plan.error))
            self.assertEqual(doc.to_bytes(), before)
            cad.file.import_.block(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
            after = doc.to_bytes()
            exported = json.loads(cad.blocks.edit(doc, operation="export").library)
            child = next(b for b in exported["blocks"] if b["name"] == "Yeni çocuk")
            self.assertIn("Açıklık", [p["name"] for p in child["dynamic"]["parameters"]])
            parent = next(b for b in exported["blocks"] if b["name"] == "Kapı (dinamik)")
            self.assertEqual(parent["entities"][-1]["parameters"], {"Açıklık": 1.0})
            self.assertEqual(cad.Document.from_bytes(after).to_bytes(), after)
            doc.undo()
            self.assertEqual(doc.to_bytes(), before)
            doc.redo()
            self.assertEqual(doc.to_bytes(), after)


class BlockLibraryFormulaUpdate(unittest.TestCase):
    def formula_drawing(self):
        doc, library = drawing()
        dynamic = library["blocks"][0]["dynamic"]
        dynamic["parameters"].append(dict(kind="linear", name="Yarım",
                                          **{"from": dict(x=0, y=0), "to": dict(x=.45, y=0)},
                                          rule=dict(expression="@Genişlik / 2")))
        cad.blocks.edit(doc, operation="dynamic", block=doc.blocks()[0].id,
                        dynamic=cad.DynamicBlock.from_json(dynamic))
        return doc, json.loads(cad.blocks.edit(doc, operation="export").library)

    def values(self, doc):
        return cad.blocks.parameters(doc, operation="get", uids=[r.uid for r in doc.entities()]).to_json()["inserts"]

    def test_library_formula_change_recomputes_each_existing_instance_without_resetting_inputs(self):
        doc, library = self.formula_drawing()
        before = doc.to_bytes()
        inputs = [{k: v for k, v in row["values"].items() if k != "Yarım"} for row in self.values(doc)]
        library["blocks"][0]["dynamic"]["parameters"][-1]["rule"]["expression"] = "@Genişlik / 3"
        arguments = dict(operation="import", library=json.dumps(library), replace=True)
        plan = cad.blocks.edit.answer(doc, **arguments, op="plan")
        self.assertEqual(plan.status, "completed", str(plan.error))
        self.assertEqual(doc.to_bytes(), before)
        cad.blocks.edit(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
        rows = self.values(doc)
        for row, kept in zip(rows, inputs):
            self.assertEqual({k: v for k, v in row["values"].items() if k != "Yarım"}, kept)
            self.assertAlmostEqual(row["values"]["Yarım"], kept["Genişlik"] / 3)
        after = doc.to_bytes()
        self.assertEqual(cad.Document.from_bytes(after).to_bytes(), after)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)
        doc.redo()
        self.assertEqual(doc.to_bytes(), after)

    def test_formula_change_refreshes_an_existing_parent_not_in_the_incoming_library(self):
        doc, library = self.formula_drawing()
        child = library["blocks"][0]
        parent = dict(id="22222222-3333-4444-8555-666666666666", name="Taşıyıcı",
                      base=dict(x=0, y=0), entities=[dict(kind="insert", id=1, layerId="", attrs={},
                      block=child["id"], p=dict(x=0, y=0), scale=1, rotation=0,
                      parameters={"Genişlik": 1.2, "Yarım": .6})])
        library["blocks"].append(parent)
        cad.blocks.edit(doc, operation="import", library=json.dumps(library))
        before = doc.to_bytes()
        child["dynamic"]["parameters"][-1]["rule"]["expression"] = "@Genişlik / 3"
        library["blocks"] = [child]
        cad.blocks.edit(doc, operation="import", library=json.dumps(library), replace=True)
        exported = json.loads(cad.blocks.edit(doc, operation="export").library)
        outer = next(b for b in exported["blocks"] if b["name"] == "Taşıyıcı")
        values = outer["entities"][0]["parameters"]
        self.assertEqual(values["Genişlik"], 1.2)
        self.assertAlmostEqual(values["Yarım"], .4)
        saved = doc.to_bytes()
        self.assertEqual(cad.Document.from_bytes(saved).to_bytes(), saved)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)

    def test_formula_invalid_for_one_existing_instance_refuses_all_phases_atomically(self):
        doc, library = self.formula_drawing()
        before = doc.to_bytes()
        # Default .9 resolves to 9; the existing 1.0 instance divides by zero.
        library["blocks"][0]["dynamic"]["parameters"][-1]["rule"]["expression"] = "@Genişlik / abs(@Genişlik - 1)"
        for operation in ("validate", "plan", "execute"):
            answer = cad.blocks.edit.answer(doc, operation="import", library=json.dumps(library),
                                            replace=True, op=operation)
            self.assertEqual(answer.status, "failed", operation)
            self.assertEqual(answer.error.code, "invalid_parameter_value")
            self.assertEqual(answer.error.path, "library")
            self.assertEqual(doc.to_bytes(), before)

    def test_file_redefinition_refreshes_formulas_and_keeps_one_undo(self):
        doc, library = self.formula_drawing()
        before = doc.to_bytes()
        source = cad.Document.from_bytes(before)
        dynamic = library["blocks"][0]["dynamic"]
        dynamic["parameters"][-1]["rule"]["expression"] = "@Genişlik / 3"
        cad.blocks.edit(source, operation="dynamic", block=source.blocks()[0].id,
                        dynamic=cad.DynamicBlock.from_json(dynamic))
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "formulas.dxf"
            source.save(path)
            arguments = dict(path=str(path), mode="blocks", replace=True)
            plan = cad.file.import_.block.answer(doc, **arguments, op="plan")
            self.assertEqual(plan.status, "completed", str(plan.error))
            self.assertEqual(doc.to_bytes(), before)
            cad.file.import_.block(doc, **arguments, expected=cad.Expected(plan=plan.plan_id))
            for row in self.values(doc):
                self.assertAlmostEqual(row["values"]["Yarım"], row["values"]["Genişlik"] / 3)
            saved = doc.to_bytes()
            self.assertEqual(cad.Document.from_bytes(saved).to_bytes(), saved)
            doc.undo()
            self.assertEqual(doc.to_bytes(), before)


class BlockPublicationMetadata(unittest.TestCase):
    def published(self):
        return cad.Document.from_bytes((ROOT / "fixtures/kcad/v2/block-publication.kcad").read_bytes())

    def test_publication_plan_and_single_undo_keep_geometry_and_local_counter(self):
        doc = self.published()
        block = doc.blocks()[0]
        before = doc.to_bytes()
        entities = [r.entity.to_json() for r in doc.entities()]
        identity = block.card.publication.to_json()
        identity["release"] = 3
        identity["typeName"] = "Güncel tek kanat"
        args = dict(operation="card", block=block.id,
                    publication=cad.BlockPublication.from_json(identity))
        plan = cad.blocks.edit.answer(doc, **args, op="plan")
        self.assertEqual(plan.status, "completed")
        self.assertEqual(doc.to_bytes(), before)
        answer = cad.blocks.edit.answer(doc, **args, expected=cad.Expected(plan=plan.plan_id))
        self.assertEqual(answer.status, "completed")
        self.assertEqual(doc.blocks()[0].card.version, 7)
        self.assertEqual(doc.blocks()[0].card.publication.to_json(), identity)
        self.assertEqual([r.entity.to_json() for r in doc.entities()], entities)
        saved = doc.to_bytes()
        self.assertEqual(cad.Document.from_bytes(saved).to_bytes(), saved)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)
        doc.redo()
        self.assertEqual(doc.to_bytes(), saved)

    def test_edit_counter_and_library_transfer_do_not_rewrite_publication_identity(self):
        doc = self.published()
        block = doc.blocks()[0]
        identity = block.card.publication.to_json()
        geometry = [e.to_json() for e in block.entities]
        geometry.append(dict(kind="line", id=5, layerId="", attrs={},
                             a=dict(x=.06, y=.45), b=dict(x=.3, y=.45)))
        cad.blocks.edit(doc, operation="update", block=block.id,
                        entities=[cad.Entity.from_json(e) for e in geometry])
        cad.blocks.edit(doc, operation="card", block=block.id, category="Ofis/Kapılar")
        self.assertEqual(doc.blocks()[0].card.version, 8)
        self.assertEqual(doc.blocks()[0].card.publication.to_json(), identity)
        library = cad.blocks.edit(doc, operation="export").library
        other, _ = drawing()
        cad.blocks.edit(other, operation="import", library=library, replace=True)
        self.assertEqual(other.blocks()[0].card.publication.to_json(), identity)
        self.assertEqual(other.blocks()[0].card.version, 8)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "published.dxf"
            doc.save(path)
            target, _ = drawing()
            cad.file.import_.block(target, path=str(path), mode="blocks", replace=True)
            self.assertEqual(target.blocks()[0].card.publication.to_json(), identity)
        before = doc.to_bytes()
        cad.blocks.edit(doc, operation="card", block=block.id, clear_publication=True)
        self.assertNotIn("publication", doc.blocks()[0].card.to_json())
        self.assertEqual(doc.blocks()[0].card.category, "Ofis/Kapılar")
        self.assertEqual(doc.blocks()[0].card.version, 8)
        doc.undo()
        self.assertEqual(doc.to_bytes(), before)

    def test_invalid_publication_and_conflicting_detach_are_atomic_in_every_phase(self):
        doc = self.published()
        before = doc.to_bytes()
        block = doc.blocks()[0]
        original = block.card.publication.to_json()
        changes = [dict(release=0), dict(typeName=" "), dict(typeName="a"*129),
                   dict(typeName="Kapı\nStandart"), dict(familyId="00000000-0000-0000-0000-000000000000"),
                   dict(typeId="00000000-0000-0000-0000-000000000000")]
        for change in changes + [None]:
            identity = dict(original, **(change or {}))
            for phase in ("validate", "plan", "execute"):
                with self.subTest(change=change, phase=phase):
                    answer = cad.blocks.edit.answer(doc, operation="card", block=block.id,
                        publication=cad.BlockPublication.from_json(identity),
                        clear_publication=True if change is None else None, op=phase)
                    self.assertEqual(answer.status, "failed")
                    self.assertEqual(answer.error.code, "invalid_block_card")
                    self.assertEqual(answer.error.path, "publication")
                    self.assertEqual(doc.to_bytes(), before)


    def test_publication_libraries_require_version_two_and_old_libraries_stay_version_one(self):
        plain, library = drawing()
        self.assertEqual(library["version"], 1)
        doc = self.published()
        before = doc.to_bytes()
        exported = json.loads(cad.blocks.edit(doc, operation="export").library)
        self.assertEqual(exported["version"], 2)
        exported["version"] = 1
        for phase in ("validate", "plan", "execute"):
            answer = cad.blocks.edit.answer(doc, operation="import", library=json.dumps(exported),
                                            replace=True, op=phase)
            self.assertEqual(answer.status, "failed")
            self.assertEqual(answer.error.code, "invalid_library")
            self.assertEqual(doc.to_bytes(), before)
        cad.blocks.edit(plain, operation="import", library=json.dumps(library), replace=True)
