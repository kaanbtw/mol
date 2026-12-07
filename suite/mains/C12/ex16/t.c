#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_sorted_list_insert(t_list **begin, void *data, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while(h){ printf("%s", (char *)h->data); h=h->next; if(h) printf(" "); } printf("\n"); }
int main(void){
    t_list *h = 0;
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "a", cmp);
    ft_sorted_list_insert(&h, "c", cmp);
    show(h);
    while (h) { t_list *n = h->next; free(h); h = n; }
    return 0;
}
