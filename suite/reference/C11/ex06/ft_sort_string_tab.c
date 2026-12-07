static int cmp(char *a, char *b)
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i])
        i++;
    return ((unsigned char)a[i] - (unsigned char)b[i]);
}
void ft_sort_string_tab(char **tab)
{
    int i;
    int j;
    char *tmp;
    i = 0;
    while (tab[i])
    {
        j = 0;
        while (tab[j + 1])
        {
            if (cmp(tab[j], tab[j + 1]) > 0)
            {
                tmp = tab[j];
                tab[j] = tab[j + 1];
                tab[j + 1] = tmp;
            }
            j++;
        }
        i++;
    }
}
