!macro NSIS_HOOK_POSTINSTALL
  IfFileExists "$EXEDIR\models.zip" 0 done

  CreateDirectory "$APPDATA\com.bluepartner.notes"
  CreateDirectory "$APPDATA\com.bluepartner.notes\downloads"

  ClearErrors
  CopyFiles /SILENT "$EXEDIR\models.zip" "$APPDATA\com.bluepartner.notes\downloads\models.zip"
  IfErrors copy_failed copy_ok

  copy_failed:
    DetailPrint "models.zip seed copy failed"
    Goto done

  copy_ok:
    DetailPrint "models.zip seed copied to $APPDATA\com.bluepartner.notes\downloads"

  done:
!macroend
