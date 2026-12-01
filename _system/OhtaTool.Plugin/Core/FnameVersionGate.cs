using System.Collections.Generic;

namespace OhtaTool.Plugin.Core
{
    public static class FnameVersionGate
    {
        public static bool IsOutdated(string loadedVersion, IDictionary<string, string> config)
        {
            if (config == null || !config.TryGetValue(FnameSheetConfig.MinVersionKey, out string min) || !UpdateVersion.IsValid(min))
                return false;
            return UpdateVersion.IsValid(loadedVersion) && UpdateVersion.Compare(loadedVersion, min) < 0;
        }
    }
}
