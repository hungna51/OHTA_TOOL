using System.Collections.Generic;
using System.Runtime.CompilerServices;

namespace OhtaTool.Plugin.Services
{
    public static class PdfMerger
    {
        public static void Merge(IList<string> inputs, string output)
        {
            PluginAssemblyResolver.EnsureRegistered();
            MergeCore(inputs, output);
        }

        public static void StampCheckBox(
            string inputPdfPath,
            string outputPdfPath,
            double frameWidthCad,
            double frameHeightCad,
            double boxWidthCad,
            double boxHeightCad)
        {
            PluginAssemblyResolver.EnsureRegistered();
            StampCheckBoxCore(inputPdfPath, outputPdfPath, frameWidthCad, frameHeightCad, boxWidthCad, boxHeightCad);
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static void MergeCore(IList<string> inputs, string output) => PdfSharpMerge.Merge(inputs, output);

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static void StampCheckBoxCore(
            string inputPdfPath,
            string outputPdfPath,
            double frameWidthCad,
            double frameHeightCad,
            double boxWidthCad,
            double boxHeightCad) =>
            PdfSharpMerge.StampCheckBox(inputPdfPath, outputPdfPath, frameWidthCad, frameHeightCad, boxWidthCad, boxHeightCad);
    }
}
