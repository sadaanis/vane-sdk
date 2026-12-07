using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using UnityEditor;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace Vane.UnityExporter
{
    public static class VaneSceneExporter
    {
        [MenuItem("Tools/Project Vane/Export Active Scene to vane-scene.json")]
        public static void ExportActiveScene()
        {
            var scene = SceneManager.GetActiveScene();
            var path = EditorUtility.SaveFilePanel(
                "Export Vane Scene JSON",
                "",
                $"{scene.name}.vane-scene.json",
                "json"
            );
            if (string.IsNullOrEmpty(path)) return;

            var roots = scene.GetRootGameObjects();
            var entries = new List<string>();
            foreach (var go in roots)
            {
                CollectTransform(go.transform, null, entries);
            }

            var json = $"{{\n  \"exporter\": \"unity-vane-exporter\",\n  \"entities\": [\n{string.Join(",\n", entries)}\n  ]\n}}\n";
            File.WriteAllText(path, json, Encoding.UTF8);
            Debug.Log($"[Project Vane] Exported {entries.Count} entities to {path}");
        }

        private static void CollectTransform(Transform t, string parentName, List<string> entries)
        {
            var p = t.localPosition;
            var s = t.localScale;
            var parentJson = parentName == null ? "null" : $"\"{Escape(parentName)}\"";
            var kind = t.GetComponent<MeshFilter>() != null ? "MeshInstance3D" : "Node3D";
            entries.Add(
                $"    {{ \"name\": \"{Escape(t.name)}\", \"kind\": \"{kind}\", \"parent\": {parentJson}, \"position\": [{p.x:F4}, {p.y:F4}, {p.z:F4}], \"scale\": [{s.x:F4}, {s.y:F4}, {s.z:F4}] }}"
            );
            for (var i = 0; i < t.childCount; i++)
            {
                CollectTransform(t.GetChild(i), t.name, entries);
            }
        }

        private static string Escape(string s) => s.Replace("\\", "\\\\").Replace("\"", "\\\"");
    }
}
