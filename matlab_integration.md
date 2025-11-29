# Using the Rust Library from MATLAB

Your Rust project has been compiled into a C-compatible dynamic library. Here’s how to use it from MATLAB on Windows 11.

## 1. Locate the Library File

The compiler has created a dynamic library file. Since you are targeting Windows, the file will be named `html_to_clipboard.dll`.

You can find it in the following directory:
`target/x86_64-pc-windows-gnu/release/html_to_clipboard.dll`

## 2. Prepare Your MATLAB Environment

1.  **Copy the Library:** Copy the `html_to_clipboard.dll` file from the `target/x86_64-pc-windows-gnu/release` directory into your current MATLAB working directory, or add its location to the MATLAB path.

2.  **Clean Up Cargo Configuration:**
    Remember that a `.cargo/config.toml` file was created to facilitate cross-compilation. This file is not part of your core project and can interfere with future local builds or other cross-compilation targets. It is recommended to remove it after you have successfully built your Windows DLL:
    ```bash
    rm .cargo/config.toml
    ```
    You may also want to remove the `.cargo` directory if it's empty after removing `config.toml`.

3.  **Check MATLAB's Bitness:** Make sure your MATLAB version is 64-bit, as the Rust library has been compiled for a 64-bit target. You can check this by typing `mex -setup` in the MATLAB command window.

## 3. MATLAB Script

Here is a sample MATLAB script (`.m` file) that demonstrates how to load the library and call the function.

```matlab
% Script: test_html_clipboard.m

% 1. Define the library name and path
libName = 'html_to_clipboard'; % The name of your .dll file (without the extension)
libPath = './html_to_clipboard.dll'; % Path to the .dll file

% 2. Check if the library is already loaded
if ~libisloaded(libName)
    % If not loaded, load the library.
    % You need a header file for MATLAB to understand the function signature.
    % We can create a simple one on the fly.
    
    % Create a dummy header file content
    headerContent = 'void copy_html_to_clipboard(const char* html_content);';
    
    % Write the header to a file
    headerFile = 'html_to_clipboard.h';
    fid = fopen(headerFile, 'w');
    fprintf(fid, headerContent);
    fclose(fid);
    
    % Load the library with the header
    loadlibrary(libPath, headerFile);
    
    % Optional: Clean up the dummy header file
    delete(headerFile);
end

% 3. Define the HTML content to copy
htmlString = '<h1>Hello from MATLAB!</h1><p>This is a table:</p><table border="1"><tr><td>A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>';

% 4. Call the function from the Rust library
% The first argument is the library name, the second is the function name,
% and subsequent arguments are the function parameters.
calllib(libName, 'copy_html_to_clipboard', htmlString);

fprintf('HTML content has been copied to the clipboard!\n');

% 5. Unload the library when done (optional)
% unloadlibrary(libName);
```

### How to Run the MATLAB Script

1.  Save the code above as a file named `test_html_clipboard.m` in the same directory where you placed your `.dll` file.
2.  Open MATLAB and navigate to that directory.
3.  Run the script by typing `test_html_clipboard` in the MATLAB command window and pressing Enter.

After running the script, your clipboard will contain the HTML defined in the `htmlString` variable. You can then paste it into an application like Microsoft Word or Outlook to verify that the HTML is rendered correctly.
