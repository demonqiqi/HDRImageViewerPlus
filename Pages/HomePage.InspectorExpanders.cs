using HdrImageViewer.Services;
using Microsoft.UI.Xaml.Controls;

namespace HdrImageViewer.Pages;

public sealed partial class HomePage
{
    private void InitializeInspectorExpanders()
    {
        Bind(FileExpander, InspectorSections.File);
        Bind(ExifExpander, InspectorSections.Exif);
        Bind(HdrInfoExpander, InspectorSections.Hdr);
        Bind(DisplayModeExpander, InspectorSections.DisplayMode);
        Bind(DiagnosticsExpander, InspectorSections.Diagnostics);

        void Bind(Expander expander, InspectorSections section)
        {
            expander.IsExpanded = (_settings.ExpandedInspectorSections & section) != 0;
            expander.RegisterPropertyChangedCallback(Expander.IsExpandedProperty, (_, _) =>
                AppSettingsService.SetInspectorSectionExpanded(section, expander.IsExpanded));
        }
    }
}
