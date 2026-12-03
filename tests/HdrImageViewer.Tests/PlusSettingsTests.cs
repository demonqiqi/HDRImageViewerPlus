using HdrImageViewer.Services;
using Xunit;

namespace HdrImageViewer.Tests;

public sealed class PlusSettingsTests
{
    [Fact]
    public void LegacySettingsRememberIndependentDetailGroups()
    {
        var path = Path.GetTempFileName();
        try
        {
            File.WriteAllText(path, """{"ShowFilmstrip":false}""");
            using var scope = AppSettingsService.OverrideFilePathForTesting(path);
            Assert.Equal(InspectorSections.File | InspectorSections.Exif, AppSettingsService.Current.ExpandedInspectorSections);

            AppSettingsService.SetInspectorSectionExpanded(InspectorSections.File, false);
            AppSettingsService.SetInspectorSectionExpanded(InspectorSections.Diagnostics, true);
            AppSettingsService.FlushPendingSave();
            var restored = AppSettingsService.LoadSettings(path);
            Assert.Equal(InspectorSections.Exif | InspectorSections.Diagnostics, restored.ExpandedInspectorSections);
            Assert.False(restored.ShowFilmstrip);
        }
        finally
        {
            File.Delete(path);
        }
    }
}
