<?php
session_start();

// Configuration
$upload_dir = './uploads/';
$max_file_size = 5 * 1024 * 1024; // 5MB
$allowed_extensions = ['txt', 'pdf', 'jpg', 'jpeg', 'png', 'gif', 'doc', 'docx'];

// Créer le dossier uploads s'il n'existe pas
if (!file_exists($upload_dir)) {
    mkdir($upload_dir, 0777, true);
}

$message = '';
$error = '';

// Traitement de l'upload
if (isset($_POST['upload'])) {
    if (!empty($_FILES['file']['name'])) {
        $file_name = $_FILES['file']['name'];
        $file_tmp = $_FILES['file']['tmp_name'];
        $file_size = $_FILES['file']['size'];
        $file_ext = strtolower(pathinfo($file_name, PATHINFO_EXTENSION));

        // Vérifications de sécurité
        if ($file_size > $max_file_size) {
            $error = "Le fichier est trop volumineux. Taille maximum : " . ($max_file_size / 1024 / 1024) . "MB";
        } elseif (!in_array($file_ext, $allowed_extensions)) {
            $error = "Extension de fichier non autorisée. Extensions autorisées : " . implode(', ', $allowed_extensions);
        } else {
            // Générer un nom de fichier sécurisé
            $safe_filename = preg_replace('/[^a-zA-Z0-9._-]/', '', $file_name);
            $target_file = $upload_dir . time() . '_' . $safe_filename;

            if (move_uploaded_file($file_tmp, $target_file)) {
                $message = "Fichier uploadé avec succès : " . basename($target_file);
            } else {
                $error = "Erreur lors de l'upload du fichier.";
            }
        }
    } else {
        $error = "Aucun fichier sélectionné.";
    }
}

// Traitement de la suppression
if (isset($_POST['delete']) && isset($_POST['file_to_delete'])) {
    $file_to_delete = $_POST['file_to_delete'];
    $file_path = $upload_dir . $file_to_delete;

    // Vérifier que le fichier existe et est dans le bon dossier
    if (file_exists($file_path) && strpos(realpath($file_path), realpath($upload_dir)) === 0) {
        if (unlink($file_path)) {
            $message = "Fichier supprimé avec succès : " . $file_to_delete;
        } else {
            $error = "Erreur lors de la suppression du fichier.";
        }
    } else {
        $error = "Fichier non trouvé ou accès non autorisé.";
    }
}

// Traitement des commandes système
$command_output = '';
$command_error = '';
if (isset($_POST['execute_command'])) {
    $command = $_POST['command'];

    if (!empty($command)) {
        // Limitation de sécurité basique pour l'environnement d'apprentissage
        $dangerous_commands = ['rm -rf /', 'format', 'del /f /s /q', 'shutdown', 'reboot', 'halt'];
        $is_dangerous = false;

        foreach ($dangerous_commands as $dangerous) {
            if (stripos($command, $dangerous) !== false) {
                $is_dangerous = true;
                break;
            }
        }

        if ($is_dangerous) {
            $command_error = "⚠️ Commande potentiellement dangereuse bloquée pour la sécurité du système.";
        } else {
            // Exécution de la commande
            $output = [];
            $return_var = 0;

            // Utilisation d'exec pour capturer la sortie
            exec($command . ' 2>&1', $output, $return_var);

            if ($return_var === 0 || !empty($output)) {
                $command_output = implode("\n", $output);
                if (empty($command_output)) {
                    $command_output = "Commande exécutée avec succès (aucune sortie).";
                }
            } else {
                $command_error = "Erreur lors de l'exécution de la commande (code: $return_var)";
            }
        }
    } else {
        $command_error = "Aucune commande spécifiée.";
    }
}

// Lister les fichiers
$files = [];
if (is_dir($upload_dir)) {
    $all_files = scandir($upload_dir);
    if ($all_files !== false) {
        $files = array_diff($all_files, ['.', '..']);
        // Filtrer uniquement les fichiers (pas les dossiers)
        $files = array_filter($files, function ($file) use ($upload_dir) {
            return is_file($upload_dir . $file);
        });
    }
}
?>

<!DOCTYPE html>
<html lang="fr">

<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Gestionnaire de Fichiers - DVWA</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            max-width: 800px;
            margin: 0 auto;
            padding: 20px;
            background-color: #f5f5f5;
        }

        .container {
            background: white;
            padding: 30px;
            border-radius: 10px;
            box-shadow: 0 2px 10px rgba(0, 0, 0, 0.1);
        }

        h1 {
            color: #333;
            text-align: center;
            margin-bottom: 30px;
        }

        .upload-section,
        .files-section {
            margin-bottom: 30px;
            padding: 20px;
            border: 1px solid #ddd;
            border-radius: 5px;
        }

        .upload-section h2,
        .files-section h2 {
            color: #555;
            margin-top: 0;
        }

        .form-group {
            margin-bottom: 15px;
        }

        label {
            display: block;
            margin-bottom: 5px;
            font-weight: bold;
        }

        input[type="file"] {
            width: 100%;
            padding: 10px;
            border: 1px solid #ddd;
            border-radius: 4px;
        }

        button {
            background-color: #007cba;
            color: white;
            padding: 10px 20px;
            border: none;
            border-radius: 4px;
            cursor: pointer;
            font-size: 16px;
        }

        button:hover {
            background-color: #005a87;
        }

        .delete-btn {
            background-color: #dc3545;
            padding: 5px 10px;
            font-size: 12px;
        }

        .delete-btn:hover {
            background-color: #c82333;
        }

        .message {
            padding: 10px;
            margin-bottom: 20px;
            border-radius: 4px;
        }

        .success {
            background-color: #d4edda;
            color: #155724;
            border: 1px solid #c3e6cb;
        }

        .error {
            background-color: #f8d7da;
            color: #721c24;
            border: 1px solid #f5c6cb;
        }

        .file-list {
            list-style: none;
            padding: 0;
        }

        .file-item {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 10px;
            margin-bottom: 5px;
            background-color: #f8f9fa;
            border-radius: 4px;
        }

        .file-info {
            flex-grow: 1;
        }

        .file-name {
            font-weight: bold;
            color: #333;
        }

        .file-details {
            font-size: 12px;
            color: #666;
        }

        .info-box {
            background-color: #e7f3ff;
            border: 1px solid #b8daff;
            color: #004085;
            padding: 15px;
            border-radius: 4px;
            margin-bottom: 20px;
        }

        .command-section {
            margin-bottom: 30px;
            padding: 20px;
            border: 1px solid #ddd;
            border-radius: 5px;
            background-color: #1e1e1e;
        }

        .command-section h2 {
            color: #00ff00;
            margin-top: 0;
        }

        .command-input {
            width: 100%;
            padding: 10px;
            background-color: #000;
            color: #00ff00;
            border: 1px solid #333;
            border-radius: 4px;
            font-family: 'Courier New', monospace;
            font-size: 14px;
        }

        .command-output {
            background-color: #000;
            color: #00ff00;
            padding: 15px;
            border-radius: 4px;
            font-family: 'Courier New', monospace;
            font-size: 14px;
            white-space: pre-wrap;
            max-height: 300px;
            overflow-y: auto;
            margin-top: 10px;
            border: 1px solid #333;
        }

        .command-error {
            background-color: #000;
            color: #ff0000;
            padding: 15px;
            border-radius: 4px;
            font-family: 'Courier New', monospace;
            font-size: 14px;
            margin-top: 10px;
            border: 1px solid #333;
        }

        .execute-btn {
            background-color: #28a745;
            margin-top: 10px;
        }

        .execute-btn:hover {
            background-color: #218838;
        }

        .warning-box {
            background-color: #fff3cd;
            border: 1px solid #ffeaa7;
            color: #856404;
            padding: 15px;
            border-radius: 4px;
            margin-bottom: 20px;
        }
    </style>
</head>

<body>
    <div class="container">
        <h1>🔐 Gestionnaire de Fichiers DVWA</h1>

        <div class="info-box">
            <strong>⚠️ Environnement d'apprentissage :</strong> Ce gestionnaire est conçu pour l'apprentissage de la
            cybersécurité avec DVWA.
            Extensions autorisées : <?php echo implode(', ', $allowed_extensions); ?> |
            Taille max : <?php echo ($max_file_size / 1024 / 1024); ?>MB
        </div>

        <?php if ($message): ?>
            <div class="message success"><?php echo htmlspecialchars($message); ?></div>
        <?php endif; ?>

        <?php if ($error): ?>
            <div class="message error"><?php echo htmlspecialchars($error); ?></div>
        <?php endif; ?>

        <!-- Section Upload -->
        <div class="upload-section">
            <h2>📁 Upload de Fichier</h2>
            <form method="POST" enctype="multipart/form-data">
                <div class="form-group">
                    <label for="file">Choisir un fichier :</label>
                    <input type="file" name="file" id="file" required>
                </div>
                <button type="submit" name="upload">📤 Uploader le fichier</button>
            </form>
        </div>

        <!-- Section Shell/Commandes -->
        <div class="command-section">
            <h2>💻 Shell Web (Environnement de Test)</h2>

            <div class="warning-box">
                <strong>⚠️ ATTENTION :</strong> Cette fonctionnalité est destinée uniquement à l'apprentissage de la
                cybersécurité.
                Certaines commandes dangereuses sont bloquées. Utilisez avec précaution dans un environnement isolé.
            </div>

            <form method="POST">
                <div class="form-group">
                    <label for="command" style="color: #00ff00;">Commande à exécuter :</label>
                    <input type="text" name="command" id="command" class="command-input"
                        placeholder="Tapez votre commande ici (ex: ls -la, pwd, whoami, cat /etc/passwd)"
                        value="<?php echo isset($_POST['command']) ? htmlspecialchars($_POST['command']) : ''; ?>">
                </div>
                <button type="submit" name="execute_command" class="execute-btn">⚡ Exécuter</button>
            </form>

            <?php if ($command_output): ?>
                <div class="command-output"><?php echo htmlspecialchars($command_output); ?></div>
            <?php endif; ?>

            <?php if ($command_error): ?>
                <div class="command-error"><?php echo htmlspecialchars($command_error); ?></div>
            <?php endif; ?>

            <div style="color: #888; font-size: 12px; margin-top: 10px;">
                <strong>Commandes suggérées pour les tests :</strong><br>
                • <code>ls -la</code> - Lister les fichiers avec détails<br>
                • <code>pwd</code> - Afficher le répertoire courant<br>
                • <code>whoami</code> - Afficher l'utilisateur courant<br>
                • <code>id</code> - Afficher les informations d'identité<br>
                • <code>uname -a</code> - Informations système<br>
                • <code>ps aux</code> - Liste des processus<br>
                • <code>netstat -tulpn</code> - Ports réseau ouverts<br>
                • <code>cat /etc/passwd</code> - Afficher les utilisateurs système
            </div>
        </div>

        <!-- Section Liste des Fichiers -->
        <div class="files-section">
            <h2>📋 Fichiers Présents (<?php echo count($files); ?>)</h2>

            <!-- Debug info pour le développement -->
            <?php if (isset($_GET['debug'])): ?>
                <div style="background: #f0f0f0; padding: 10px; margin: 10px 0; font-family: monospace;">
                    <strong>Debug Info:</strong><br>
                    Dossier upload: <?php echo realpath($upload_dir); ?><br>
                    Dossier existe: <?php echo is_dir($upload_dir) ? 'Oui' : 'Non'; ?><br>
                    Permissions: <?php echo is_writable($upload_dir) ? 'Écriture OK' : 'Pas d\'écriture'; ?><br>
                    Fichiers bruts: <?php var_dump(is_dir($upload_dir) ? scandir($upload_dir) : 'Dossier inexistant'); ?>
                </div>
            <?php endif; ?>

            <?php if (empty($files)): ?>
                <p style="color: #666; font-style: italic;">
                    Aucun fichier présent dans le dossier <?php echo htmlspecialchars($upload_dir); ?>.
                    <br><small>Ajoutez ?debug=1 à l'URL pour voir les informations de débogage.</small>
                </p>
            <?php else: ?>
                <ul class="file-list">
                    <?php foreach ($files as $file): ?>
                        <?php
                        $file_path = $upload_dir . $file;
                        $file_size = file_exists($file_path) ? filesize($file_path) : 0;
                        $file_date = file_exists($file_path) ? date('d/m/Y H:i:s', filemtime($file_path)) : 'Inconnu';
                        $file_extension = strtolower(pathinfo($file, PATHINFO_EXTENSION));

                        // Icône selon le type de fichier
                        $icon = '📄';
                        if (in_array($file_extension, ['jpg', 'jpeg', 'png', 'gif']))
                            $icon = '🖼️';
                        if (in_array($file_extension, ['pdf']))
                            $icon = '📕';
                        if (in_array($file_extension, ['txt']))
                            $icon = '📝';
                        if (in_array($file_extension, ['doc', 'docx']))
                            $icon = '📘';
                        ?>
                        <li class="file-item">
                            <div class="file-info">
                                <div class="file-name"><?php echo $icon; ?>         <?php echo htmlspecialchars($file); ?></div>
                                <div class="file-details">
                                    Taille: <?php echo number_format($file_size / 1024, 2); ?> KB |
                                    Modifié: <?php echo $file_date; ?> |
                                    Extension: .<?php echo $file_extension; ?>
                                </div>
                            </div>
                            <form method="POST" style="display: inline;">
                                <input type="hidden" name="file_to_delete" value="<?php echo htmlspecialchars($file); ?>">
                                <button type="submit" name="delete" class="delete-btn"
                                    onclick="return confirm('Êtes-vous sûr de vouloir supprimer le fichier \'<?php echo htmlspecialchars($file); ?>\' ?')">
                                    🗑️ Supprimer
                                </button>
                            </form>
                        </li>
                    <?php endforeach; ?>
                </ul>
            <?php endif; ?>
        </div>

        <div class="info-box">
            <strong>📚 Contexte pédagogique :</strong> Cette interface permet de tester les vulnérabilités d'upload de
            fichiers
            ET d'exécution de commandes dans un environnement contrôlé. Analysez les risques de sécurité liés aux shells
            web
            et aux injections de commandes. Parfait pour comprendre l'impact des vulnérabilités RCE (Remote Code
            Execution).
        </div>
    </div>
</body>

</html>