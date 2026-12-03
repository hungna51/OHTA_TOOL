using System;
using System.Collections.Generic;
#if ZWCAD
using ZwSoft.ZwCAD.Runtime;
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Colors;
#else
using Autodesk.AutoCAD.Runtime;
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Colors;
#endif

namespace ZwCadPlugin
{
    public class DemoCommands
    {
        [CommandMethod("CS_DOIMAU")]
        public void DoiMauDoiTuong()
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null) return;

            Editor ed = doc.Editor;
            Database db = doc.Database;

            PromptSelectionOptions opt = new PromptSelectionOptions();
            opt.MessageForAdding = "\n[C# Plugin] Quet chon cac doi tuong can kiem tra va doi mau: ";
            
            PromptSelectionResult selRes = ed.GetSelection(opt);
            if (selRes.Status != PromptStatus.OK || selRes.Value == null)
            {
                ed.WriteMessage("\n[C# Plugin] Ban da huy chon hoac khong co doi tuong nao duoc chon.\n");
                return;
            }

            SelectionSet ss = selRes.Value;
            ed.WriteMessage($"\n--- [C# Plugin] Dang xu ly {ss.Count} doi tuong... ---");

            Dictionary<string, int> layerCount = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase);
            Dictionary<string, int> typeCount = new Dictionary<string, int>(StringComparer.OrdinalIgnoreCase);

            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                int modifiedCount = 0;

                foreach (SelectedObject selObj in ss)
                {
                    if (selObj == null) continue;

                    DBObject obj = tr.GetObject(selObj.ObjectId, OpenMode.ForWrite);
                    if (obj is Entity ent)
                    {
                        string typeName = ent.GetType().Name;
                        if (!typeCount.ContainsKey(typeName)) typeCount[typeName] = 0;
                        typeCount[typeName]++;

                        string layerName = ent.Layer;
                        if (!layerCount.ContainsKey(layerName)) layerCount[layerName] = 0;
                        layerCount[layerName]++;

                        ent.ColorIndex = 1;
                        modifiedCount++;
                    }
                }

                tr.Commit();

                ed.WriteMessage($"\n-> Thanh cong! Da doi mau {modifiedCount} doi tuong sang mau DO (Red).");
                ed.WriteMessage("\n--- THONG KE THEO LOAI DOI TUONG ---");
                foreach (var kvp in typeCount)
                {
                    ed.WriteMessage($"\n   + {kvp.Key}: {kvp.Value} doi tuong");
                }

                ed.WriteMessage("\n--- THONG KE THEO LAYER ---");
                foreach (var kvp in layerCount)
                {
                    ed.WriteMessage($"\n   * Layer [{kvp.Key}]: {kvp.Value} doi tuong");
                }
                ed.WriteMessage("\n----------------------------------------\n");
            }
        }

        [CommandMethod("CS_DOCCHU")]
        public void DocChuVaLayer()
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null) return;

            Editor ed = doc.Editor;
            Database db = doc.Database;

            TypedValue[] filterList = new TypedValue[]
            {
                new TypedValue((int)DxfCode.Start, "TEXT,MTEXT")
            };
            SelectionFilter filter = new SelectionFilter(filterList);

            PromptSelectionOptions opt = new PromptSelectionOptions();
            opt.MessageForAdding = "\n[C# Plugin] Quet chon cac chu Text / MText can doc: ";

            PromptSelectionResult selRes = ed.GetSelection(opt, filter);
            if (selRes.Status != PromptStatus.OK || selRes.Value == null)
            {
                ed.WriteMessage("\n[C# Plugin] Khong co chu Text/MText nao duoc chon.\n");
                return;
            }

            SelectionSet ss = selRes.Value;
            ed.WriteMessage($"\n--- [C# Plugin] Tim thay {ss.Count} doi tuong Text/MText ---");

            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                int index = 1;
                foreach (SelectedObject selObj in ss)
                {
                    if (selObj == null) continue;

                    DBObject obj = tr.GetObject(selObj.ObjectId, OpenMode.ForRead);
                    string textContent = "";
                    string layerName = "";

                    if (obj is DBText dbText)
                    {
                        textContent = dbText.TextString;
                        layerName = dbText.Layer;
                    }
                    else if (obj is MText mText)
                    {
                        textContent = mText.Contents;
                        layerName = mText.Layer;
                    }

                    ed.WriteMessage($"\n [{index++}] Layer: \"{layerName}\" | Noi dung: \"{textContent}\"");
                }

            }
            ed.WriteMessage("\n----------------------------------------------------\n");
        }
    }
}
