#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_foreach_if(t_list *begin, void (*f)(void *), void *data_ref, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    ft_list_foreach_if(0, show, "a", cmp);
    printf("E\n");
    t_list *h = mk("b", mk("c", 0));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("N\n");
    fr(h);
    h = mk("a", mk("a", 0));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("\n");
    fr(h);
    return 0;
}
