param([string]$To)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$all = [System.Windows.Forms.SystemInformation]::VirtualScreen
$picture = [System.Drawing.Bitmap]::new($all.Width, $all.Height)
$paper = [System.Drawing.Graphics]::FromImage($picture)
$paper.CopyFromScreen($all.Left, $all.Top, 0, 0, $picture.Size)
$picture.Save($To, [System.Drawing.Imaging.ImageFormat]::Png)
