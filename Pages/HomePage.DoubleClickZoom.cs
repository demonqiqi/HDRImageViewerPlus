using HdrImageViewer.Presentation;
using Microsoft.UI.Input;
using Microsoft.UI.Xaml.Input;
using Windows.Foundation;

namespace HdrImageViewer.Pages;

public sealed partial class HomePage
{
    private readonly record struct PreviewAnchor(double X, double Y, Point? ViewportPosition = null);
    private sealed record PreviewView(bool Fit, bool Fill, double ActualSizeRatio, PreviewAnchor Center);

    private PreviewView? _previousPreview;
    private bool _exactZoomAnchor;

    private async void ImageSurface_DoubleTapped(object sender, DoubleTappedRoutedEventArgs e)
    {
        if (!_settings.DoubleClickActualSizeEnabled || !ViewModel.HasImage || _isCropModeEnabled
            || e.PointerDeviceType != PointerDeviceType.Mouse || _isCompanionMediaPlaybackActive)
        {
            return;
        }

        e.Handled = true;
        try
        {
            CommitNativeZoom();
            if (ImageSurface.Height <= 0 || PreviewSurface.ActualWidth <= 0 || PreviewSurface.ActualHeight <= 0) return;
            var aspect = ImageSurface.Width / ImageSurface.Height;
            var fit = ViewerViewportMath.CalculateFitSize(PreviewSurface.ActualWidth, PreviewSurface.ActualHeight, aspect);
            if (fit.Width <= 0) return;
            var actualScale = CalculateActualSizeZoomScale();
            if (_previousPreview is { } previous)
            {
                _previousPreview = null;
                _actualSizeCts?.Cancel();
                var target = previous.ActualSizeRatio * actualScale;
                if (previous.Fit) target = 1;
                if (previous.Fill)
                {
                    target = ViewerViewportMath.CalculateFillSize(PreviewSurface.ActualWidth, PreviewSurface.ActualHeight, aspect).Width / fit.Width;
                }
                AnimateZoomTo(target, previous.Fit, previous.Fill, previous.Center);
                return;
            }

            if (!TryCaptureViewportAnchor(out var centerX, out var centerY, out _, out _)
                || !TryCaptureViewportPointAnchor(e.GetPosition(PreviewSurface), out var x, out var y,
                    out var viewportX, out var viewportY)) return;

            var snapshot = new PreviewView(_isFitZoom || _zoomTargetFit, _isFillZoom || _zoomTargetFill,
                ImageSurface.Width / fit.Width / actualScale, new PreviewAnchor(centerX, centerY));
            _previousPreview = snapshot;
            if (!await ApplyZoomPercentageAsync(100, anchor: new PreviewAnchor(x, y, new Point(viewportX, viewportY)))
                && ReferenceEquals(_previousPreview, snapshot))
            {
                _previousPreview = null;
            }
        }
        catch (Exception ex)
        {
            HandleUnexpectedUiException(ex);
        }
    }
}
