#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

t_list *ft_list_find(t_list *begin, void *data_ref, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    printf("%d\n", ft_list_find(0, "a", cmp) == 0);
    t_list *h = mk("a", mk("b", mk("a", 0)));
    printf("%d\n%s\n%d\n", ft_list_find(h, "a", cmp) == h, (char *)ft_list_find(h, "b", cmp)->data, ft_list_find(h, "z", cmp) == 0);
    fr(h);
    return 0;
}
