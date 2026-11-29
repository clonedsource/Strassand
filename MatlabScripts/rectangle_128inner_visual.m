% Read as strings -> Doesn't break parsing.
T = readtable('../LocalData/Exports/method_diff_rectangle_128inner.csv', 'VariableNamingRule', 'preserve', 'TextType', 'string');

% Extracts dimensions out of (X,Y) -> X Y.
parseDim = @(col) cell2mat(cellfun(@(s) str2double(s), ...
    regexp(col, '\d+', 'match'), 'UniformOutput', false));
A = parseDim(T{:,1});   % [rowsA, colsA]
B = parseDim(T{:,2});   % [rowsB, colsB]

% Axes: A's row count (X) and B's column count (Y). Change if you want other dims.
x = A(:,1);
y = B(:,2);

% Height: Multi Count Ratio (column 8, already numeric)
z = T{:,8};

% Interpolate onto a 100x100 grid (works even if the data isn't a full grid)
F = scatteredInterpolant(x, y, z, 'natural', 'none');
[Xq, Yq] = meshgrid(linspace(min(x), max(x), 100), ...
    linspace(min(y), max(y), 100));
Zq = F(Xq, Yq);

% 2D Map of Efficiency
figure;
theme(gcf, 'light')
imagesc(Xq(1,:), Yq(:,1), Zq);
title('Compute Ratio (Naive / Strassen) - Inner Dims(128)');
subtitle('Strassen more efficient when >1.0 | Strassen less efficient when <1.0');
xlabel('A rows'); ylabel('B cols');
set(gca, 'YDir', 'normal');
colormap("default"); colorbar;

% Height: Compute Time Ratio (column 7, already numeric)
z = T{:,7};

% Interpolate onto a 100x100 grid (works even if the data isn't a full grid)
F = scatteredInterpolant(x, y, z, 'natural', 'none');
[Xq, Yq] = meshgrid(linspace(min(x), max(x), 100), ...
    linspace(min(y), max(y), 100));
Zq = F(Xq, Yq);

% 2D Map of Compute Time
figure;
theme(gcf, 'light')
imagesc(Xq(1,:), Yq(:,1), Zq);
title('Compute Time Ratio (Naive / Strassen) - Inner Dims(128)');
subtitle('Strassen faster when >1.0 | Strassen slower when <1.0');
xlabel('A rows'); ylabel('B cols');
set(gca, 'YDir', 'normal');
colormap("default"); colorbar;


% 3D height map
%figure;
%surf(Xq, Yq, Zq, 'EdgeColor', 'none');
%colormap(turbo); colorbar;
%xlabel('A rows'); ylabel('B cols'); zlabel('Compute Ratio');
%title('Compute Ratio Height Map');

% 3D height map
%figure;
%surf(Xq, Yq, Zq, 'EdgeColor', 'none');
%colormap(turbo); colorbar;
%xlabel('A rows'); ylabel('B cols'); zlabel('Compute Ratio');
%title('Compute Ratio Height Map');